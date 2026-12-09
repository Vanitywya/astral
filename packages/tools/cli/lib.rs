use workspace_hack as _;

pub mod adb;
pub mod addon_manifests;
pub mod android;
pub mod android_compat;
pub mod android_module;
pub mod api_diff;
pub mod api_floor;
pub mod author;
pub mod avd;
pub mod bench_lua;
pub mod changes;
pub mod check;
pub mod create;
pub mod dap;
pub mod dev;
pub mod dev_tui;
pub mod device;
pub mod discord_types;
pub mod doctor;
pub mod editor;
pub mod fingerprint;
pub mod framing;
pub mod fuzz;
pub mod i18n;
pub mod ios_package;
pub mod ios_sdk;
pub mod ios_toolchain;
pub mod ipa;
pub mod ipa_groups;
pub mod jni_bindings;
pub mod lint;
pub mod lsp;
pub mod lua_casing;
pub mod lua_enums;
pub mod lua_icons;
pub mod lua_keywords;
pub mod lua_permissions;
pub mod mcp;
pub mod objc_boxing;
pub mod palette;
pub mod pgo;
pub mod playground;
pub mod plugin_tests;
pub mod pluto;
pub mod render;
pub mod rust_magic;
pub mod settings_schema;
pub mod sideload;
pub mod stage;
pub mod stand_in;
pub mod test;
pub mod toml_get;
pub mod vphone;
pub mod vphone_client;
pub mod vphone_deploy;
pub mod vphone_session;
pub mod vphone_ssh;
pub mod watch;
pub mod worker;
pub mod workflows;
pub use astral_packaging::{
    adhoc_sign, apk_patcher, apk_signing, axml, compat, deb_reader, deb_writer, ipa_archive,
    ipa_inject, java_keystore, macho, phoenix, wire_probe, zip_align,
};
pub use astral_release::{
    apt_repo, apt_site, bump, catalog, docs_site, feed, readme, release, release_notes, signing,
    site_meta, third_party, version_bump,
};
pub use astral_tools_support::{files, flags, problems, repo, sdk_files};
