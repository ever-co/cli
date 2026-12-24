#[derive(Debug, Clone, Copy)]
pub struct CatalogEntry {
    pub product: &'static str,
    /// Other names the router accepts, for example `0` for `zero`.
    pub aliases: &'static [&'static str],
    pub npm_package: &'static str,
}

pub const PRODUCT_CATALOG: &[CatalogEntry] = &[
    CatalogEntry {
        product: "works",
        aliases: &[],
        npm_package: "ever-works-cli",
    },
    CatalogEntry {
        product: "gauzy",
        aliases: &[],
        npm_package: "ever-gauzy-cli",
    },
    CatalogEntry {
        product: "os",
        aliases: &[],
        npm_package: "ever-os-cli",
    },
    CatalogEntry {
        product: "teams",
        aliases: &[],
        npm_package: "ever-teams-cli",
    },
    CatalogEntry {
        product: "rec",
        aliases: &[],
        npm_package: "ever-rec-cli",
    },
    CatalogEntry {
        product: "hust",
        aliases: &[],
        npm_package: "ever-hust-cli",
    },
    CatalogEntry {
        product: "jobs",
        aliases: &[],
        npm_package: "ever-jobs-cli",
    },
    CatalogEntry {
        product: "dev",
        aliases: &[],
        npm_package: "ever-dev-cli",
    },
    CatalogEntry {
        product: "demand",
        aliases: &[],
        npm_package: "ever-demand-cli",
    },
    CatalogEntry {
        product: "traduora",
        aliases: &[],
        npm_package: "ever-traduora-cli",
    },
    CatalogEntry {
        product: "tech",
        aliases: &[],
        npm_package: "ever-tech-cli",
    },
    CatalogEntry {
        product: "saas",
        aliases: &[],
        npm_package: "ever-saas-cli",
    },
    CatalogEntry {
        product: "docs",
        aliases: &[],
        npm_package: "ever-docs-cli",
    },
    CatalogEntry {
        product: "digital",
        aliases: &[],
        npm_package: "ever-digital-cli",
    },
    CatalogEntry {
        product: "shop",
        aliases: &[],
        npm_package: "ever-shop-cli",
    },
    CatalogEntry {
        product: "iq",
        aliases: &[],
        npm_package: "ever-iq-cli",
    },
    CatalogEntry {
        product: "zero",
        aliases: &["0"],
        npm_package: "ever-zero-cli",
    },
    CatalogEntry {
        product: "one",
        aliases: &["1"],
        npm_package: "ever-one-cli",
    },
    CatalogEntry {
        product: "co",
        aliases: &["platform"],
        npm_package: "ever-co-cli",
    },
    CatalogEntry {
        product: "fire",
        aliases: &[],
        npm_package: "ever-fire-cli",
    },
    CatalogEntry {
        product: "pay",
        aliases: &[],
        npm_package: "ever-pay-cli",
    },
    CatalogEntry {
        product: "now",
        aliases: &[],
        npm_package: "ever-now-cli",
    },
    CatalogEntry {
        product: "ops",
        aliases: &[],
        npm_package: "ever-ops-cli",
    },
    CatalogEntry {
        product: "pinler",
        aliases: &[],
        npm_package: "ever-pinler-cli",
    },
    CatalogEntry {
        product: "async",
        aliases: &[],
        npm_package: "ever-async-cli",
    },
    CatalogEntry {
        product: "si",
        aliases: &[],
        npm_package: "ever-si-cli",
    },
    CatalogEntry {
        product: "lens",
        aliases: &[],
        npm_package: "ever-lens-cli",
    },
    CatalogEntry {
        product: "open",
        aliases: &[],
        npm_package: "ever-open-cli",
    },
    CatalogEntry {
        product: "connect",
        aliases: &[],
        npm_package: "ever-connect-cli",
    },
    CatalogEntry {
        product: "recu",
        aliases: &[],
        npm_package: "ever-recu-cli",
    },
    CatalogEntry {
        product: "sh",
        aliases: &[],
        npm_package: "ever-sh-cli",
    },
];

pub fn find(name: &str) -> Option<&'static CatalogEntry> {
    PRODUCT_CATALOG
        .iter()
        .find(|entry| entry.product == name || entry.aliases.contains(&name))
}

/// Turns an alias into its product name. Names outside the catalog are returned unchanged,
/// so community CLIs keep working.
pub fn canonical_name(name: &str) -> &str {
    find(name).map_or(name, |entry| entry.product)
}

pub fn binary_name(product: &str) -> String {
    format!("ever-{product}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const BUILT_IN_COMMANDS: &[&str] = &[
        "install", "uninstall", "update", "list", "doctor", "version", "help", "config",
    ];

    #[test]
    fn aliases_resolve_to_their_product() {
        assert_eq!(canonical_name("0"), "zero");
        assert_eq!(canonical_name("1"), "one");
        assert_eq!(canonical_name("platform"), "co");
    }

    #[test]
    fn product_and_unknown_names_are_unchanged() {
        assert_eq!(canonical_name("zero"), "zero");
        assert_eq!(canonical_name("my-plugin"), "my-plugin");
        assert!(find("my-plugin").is_none());
    }

    #[test]
    fn every_name_is_unique_and_not_a_built_in_command() {
        let mut seen = HashSet::new();
        for entry in PRODUCT_CATALOG {
            for name in std::iter::once(&entry.product).chain(entry.aliases) {
                assert!(seen.insert(*name), "duplicate name: {name}");
                assert!(!BUILT_IN_COMMANDS.contains(name), "reserved name: {name}");
            }
        }
    }

    #[test]
    fn packages_follow_the_naming_rule() {
        for entry in PRODUCT_CATALOG {
            assert_eq!(entry.npm_package, format!("ever-{}-cli", entry.product));
        }
    }
}
