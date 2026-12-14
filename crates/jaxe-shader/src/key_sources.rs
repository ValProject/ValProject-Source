                      struct Kept {
    path: &'static str,
    ours: u64,
    upstream: &'static str,
         #[cfg_attr(not(test), allow(dead_code))]
    upstream_fnv: u64,
}

const KEPT: &[Kept] = &[
    Kept {
        path: "emit/container.rs",
        ours: 0xf1dc3f294fceb9a2,
        upstream: include_str!("../key-sources/v2026.12.07.1/emit/container.rs.txt"),
        upstream_fnv: 0xf0cfca25ea016bfa,
    },
    Kept {
        path: "emit/halves.rs",
        ours: 0x4defe2b4efd2791f,
        upstream: include_str!("../key-sources/v2026.12.07.1/emit/halves.rs.txt"),
        upstream_fnv: 0x474ee13a18d0adb1,
    },
    Kept {
        path: "emit/sites.rs",
        ours: 0x866c3ad0a5994d2c,
        upstream: include_str!("../key-sources/v2026.12.07.1/emit/sites.rs.txt"),
        upstream_fnv: 0xdac6c3ea8d0a2b39,
    },
    Kept {
        path: "gfx10/fields.rs",
        ours: 0x647cc249660e18b8,
        upstream: include_str!("../key-sources/v2026.12.07.1/gfx10/fields.rs.txt"),
        upstream_fnv: 0xf5d6fb565a6504e9,
    },
    Kept {
        path: "gfx10/mod.rs",
        ours: 0x33a2c2dcb48587b8,
        upstream: include_str!("../key-sources/v2026.12.07.1/gfx10/mod.rs.txt"),
        upstream_fnv: 0xa77ca4fc175fd479,
    },
    Kept {
        path: "ir.rs",
        ours: 0xf9098e07667b825e,
        upstream: include_str!("../key-sources/v2026.12.07.1/ir.rs.txt"),
        upstream_fnv: 0xecdf44aaee8d0f5d,
    },
    Kept {
        path: "resource.rs",
        ours: 0x0ff2ce49d3e82cb6,
        upstream: include_str!("../key-sources/v2026.12.07.1/resource.rs.txt"),
        upstream_fnv: 0x4fb5316e0b5de14f,
    },
];

  pub(crate) fn keyed(path: &str, text: &'static str) -> &'static str {
    if path == "emit/lower.rs" && crate::emit::shader_opt() & crate::emit::OPT_MINMAX_EQUAL != 0 {
        return text;
    }
    KEPT.iter().find(|k| k.path == path && fnv(text) == k.ours).map_or(text, |k| k.upstream)
}

 fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

         #[test]
    fn entries_match_their_files() {
        for k in KEPT {
            let text = crate::OWN_SOURCES.iter().find(|(path, _)| *path == k.path).map(|&(_, text)| text);
            let text = text.unwrap_or_else(|| panic!("{}: not among the key's sources", k.path));
            assert_eq!(fnv(text), k.ours, "{}: changed since it was checked; drop its entry (see the module's notes)", k.path);
            assert_eq!(keyed(k.path, text), k.upstream);
        }
    }

         #[test]
    fn upstream_texts_are_whole() {
        for k in KEPT {
            assert_eq!(fnv(k.upstream), k.upstream_fnv, "{}", k.path);
            assert!(!k.upstream.contains('\r'), "{}: line ends changed", k.path);
        }
    }

         #[test]
    fn another_version_keys_by_its_own_text() {
        assert_eq!(keyed("ir.rs", "fn x() {}"), "fn x() {}");
        assert_eq!(keyed("bvh.rs", crate::OWN_SOURCES[0].1), crate::OWN_SOURCES[0].1);
    }

                        #[test]
    #[ignore]
    fn dump_keyed_sources() {
        let Some(path) = std::env::var_os("JAXE_KEY_SOURCES_DUMP") else { return };
        let mut out = Vec::new();
        for text in crate::sources() {
            out.extend_from_slice(&(text.len() as u64).to_le_bytes());
            out.extend_from_slice(text.as_bytes());
        }
        std::fs::write(path, out).unwrap();
    }
}
