use std::path::Path;

use crate::catalog;
use crate::error::{RouterError, RouterResult};
use crate::manifest::{PluginEntry, PluginManifest};
use crate::npm::{
    binary_in_prefix, detect_global_package_version, install_global_package, private_prefix,
    uninstall_global_package, InstallOutcome,
};
use crate::resolver::resolve_installed;

pub fn run(product: String, source: Option<String>) -> RouterResult<()> {
    let requested_source = source.unwrap_or_else(|| "npm".to_string());
    if requested_source != "npm" {
        return Err(RouterError::Message(format!(
            "Install source '{requested_source}' is not implemented yet. Use --from npm or omit the flag."
        )));
    }

    let entry = catalog::find(&product)
        .ok_or_else(|| RouterError::Message(format!("Unknown product '{product}'. Run: ever list")))?;

    println!("Installing {} via npm...", entry.npm_package);
    let npm_prefix = match install_global_package(entry.npm_package, None)? {
        InstallOutcome::Installed => None,
        InstallOutcome::CommandTaken => {
            let prefix = private_prefix()?;
            println!(
                "Another program already uses one of its command names. Installing into {} instead...",
                prefix.display()
            );
            if install_global_package(entry.npm_package, Some(&prefix))?
                == InstallOutcome::CommandTaken
            {
                return Err(RouterError::Message(format!(
                    "Could not install '{}': its command names are also taken in {}",
                    entry.npm_package,
                    prefix.display()
                )));
            }
            Some(prefix)
        }
    };

    let binary = resolve_installed(&product, npm_prefix.as_deref()).ok_or_else(|| {
        RouterError::Message(format!(
            "Installed '{}', but could not find '{}'",
            entry.npm_package,
            catalog::binary_name(&product)
        ))
    })?;

    let mut manifest = PluginManifest::load_or_default()?;
    let old_private_copy = manifest
        .get(&product)
        .filter(|_| npm_prefix.is_none())
        .and_then(|existing| existing.npm_prefix.clone())
        // npm's own global folder can be the private one, and then this is the copy just installed.
        .filter(|prefix| {
            !is_same_file(&binary, &binary_in_prefix(prefix, &catalog::binary_name(&product)))
        });
    let mut plugin = PluginEntry::new(
        binary.clone(),
        Some(entry.npm_package.to_string()),
        Some("npm".to_string()),
    );
    plugin.version = detect_global_package_version(entry.npm_package, npm_prefix.as_deref())?;
    plugin.installed_at = Some(timestamp::iso8601_now()?);
    plugin.npm_prefix = npm_prefix.clone();
    manifest.upsert(product.clone(), plugin);
    manifest.save()?;

    // The names are free again, so the copy from an earlier install in the private folder is unused.
    if let Some(prefix) = old_private_copy {
        if let Err(error) = uninstall_global_package(entry.npm_package, Some(&prefix)) {
            eprintln!(
                "Warning: could not remove the old copy in {}: {error}",
                prefix.display()
            );
        }
    }

    println!("Registered {} at {}", product, binary.display());
    if npm_prefix.is_some() {
        println!("Run it as 'ever {product}'. Its own commands are not on your PATH.");
    }

    Ok(())
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

pub(crate) mod timestamp {
    use chrono::Utc;
    use crate::error::{RouterError, RouterResult};

    pub fn iso8601_now() -> RouterResult<String> {
        let now = Utc::now();
        if now.timestamp() < 0 {
            return Err(RouterError::Message("Failed to format current timestamp".to_string()));
        }

        Ok(now.to_rfc3339())
    }
}
