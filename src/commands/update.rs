use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::catalog;
use crate::error::{RouterError, RouterResult};
use crate::commands::install::timestamp;
use crate::manifest::{PluginEntry, PluginManifest};
use crate::npm::{detect_global_package_version, update_global_packages};
use crate::resolver::resolve_installed;

pub fn run(product: Option<String>) -> RouterResult<()> {
    match product {
        Some(product) => update_single(product),
        None => update_all(),
    }
}

fn update_single(product: String) -> RouterResult<()> {
    let existing = PluginManifest::load_or_default()?.get(&product).cloned();
    let package_name = existing
        .as_ref()
        .and_then(|entry| entry.package.clone())
        .or_else(|| catalog::find(&product).map(|entry| entry.npm_package.to_string()))
        .ok_or_else(|| RouterError::Message(format!("Unknown product '{product}'. Run: ever list")))?;

    println!("Updating {}...", package_name);
    let npm_prefix = existing.and_then(|entry| entry.npm_prefix);
    update_global_packages(&[&package_name], npm_prefix.as_deref())?;

    // Read again: another `ever install` may have saved a product while npm ran.
    let mut manifest = PluginManifest::load_or_default()?;
    refresh_manifest_entry(&mut manifest, &product, package_name)?;
    manifest.save()?;
    println!("Updated {}.", product);
    Ok(())
}

fn update_all() -> RouterResult<()> {
    let manifest = PluginManifest::load_or_default()?;
    let installed_products: Vec<(String, String)> = manifest
        .plugins
        .iter()
        .filter_map(|(product, entry)| {
            if entry.source.as_deref() == Some("npm") {
                entry.package.clone().map(|package| (product.clone(), package))
            } else {
                None
            }
        })
        .collect();

    if installed_products.is_empty() {
        println!("No npm-installed products are registered in the manifest.");
        return Ok(());
    }

    println!("Updating {} product(s)...", installed_products.len());
    let mut by_prefix: BTreeMap<Option<PathBuf>, Vec<(String, String)>> = BTreeMap::new();
    for (product, package) in installed_products {
        let npm_prefix = manifest.get(&product).and_then(|entry| entry.npm_prefix.clone());
        by_prefix.entry(npm_prefix).or_default().push((product, package));
    }
    // Saved after each folder, so a failure in one does not lose what the others installed.
    for (npm_prefix, products) in by_prefix {
        let packages: Vec<&str> = products.iter().map(|(_, package)| package.as_str()).collect();
        update_global_packages(&packages, npm_prefix.as_deref())?;
        let mut manifest = PluginManifest::load_or_default()?;
        for (product, package) in products {
            refresh_manifest_entry(&mut manifest, &product, package)?;
        }
        manifest.save()?;
    }

    println!("Updated all registered npm products.");
    Ok(())
}

fn refresh_manifest_entry(
    manifest: &mut PluginManifest,
    product: &str,
    package_name: String,
) -> RouterResult<()> {
    let existing = manifest.get(product).cloned();
    let npm_prefix = existing.as_ref().and_then(|entry| entry.npm_prefix.clone());
    let binary = resolve_installed(product, npm_prefix.as_deref()).ok_or_else(|| {
        RouterError::Message(format!(
            "Updated '{}', but could not find '{}'",
            package_name,
            catalog::binary_name(product)
        ))
    })?;

    let mut entry = existing.unwrap_or_else(|| {
        PluginEntry::new(binary.clone(), Some(package_name.clone()), Some("npm".to_string()))
    });
    entry.binary = binary;
    entry.package = Some(package_name.clone());
    entry.source = Some("npm".to_string());
    entry.version = detect_global_package_version(&package_name, npm_prefix.as_deref())?;
    entry.installed_at = Some(timestamp::iso8601_now()?);
    manifest.upsert(product.to_string(), entry);

    Ok(())
}
