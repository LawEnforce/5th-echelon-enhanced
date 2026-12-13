//! The client DLL this launcher carries. (`dll_utils/parse.rs` and
//! `version.rs` read its version at build time; see build.rs.)

/// The client DLL built into this launcher (brotli-compressed at build
/// time), or None in a build without `embed-dll`.
pub fn bundled() -> Option<&'static [u8]> {
    #[cfg(feature = "embed-dll")]
    {
        static DLL: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        static COMPRESSED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/uplay_r1_loader.dll.brotli"));
        Some(DLL.get_or_init(|| {
            let mut out = Vec::new();
            brotli::BrotliDecompress(&mut std::io::Cursor::new(COMPRESSED), &mut out).expect("the bundled DLL decompresses");
            out
        }))
    }
    #[cfg(all(not(feature = "embed-dll"), feature = "external-client"))]
    { EXTERNAL_CLIENT.get().map(Vec::as_slice) }
    #[cfg(not(any(feature = "embed-dll", feature = "external-client")))]
    { None }
}

// The external-client candidate deliberately pins one upstream release; do not
// change this hash without reviewing the official signed release.
#[cfg(feature = "external-client")]
const EXTERNAL_VERSION: &str = "0.5.8";
#[cfg(feature = "external-client")]
const EXTERNAL_SIZE: u64 = 14_187_008;
#[cfg(feature = "external-client")]
const EXTERNAL_SHA256: &str = "91291d787ad66a6fc0d34a670e105b68deff1ca6c3bf866fdd953b59b1f1f9dd";
#[cfg(feature = "external-client")]
static EXTERNAL_CLIENT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();

#[cfg(feature = "external-client")]
fn exact_external_client(data: &[u8]) -> bool {
    use sha2::Digest as _;
    data.len() as u64 == EXTERNAL_SIZE && format!("{:x}", sha2::Sha256::digest(data)) == EXTERNAL_SHA256
}

#[cfg(feature = "external-client")]
fn read_external_client(path: &std::path::Path) -> Option<Vec<u8>> {
    if std::fs::metadata(path).ok()?.len() != EXTERNAL_SIZE { return None; }
    let data = std::fs::read(path).ok()?;
    exact_external_client(&data).then_some(data)
}

/// Obtain only the exact upstream release, through the original signed-release
/// download mechanism. The cached client is checked on every new process.
/// No game directory is modified here; existing setup checks/install remain in charge.
#[cfg(feature = "external-client")]
pub fn prepare_external_client() -> anyhow::Result<()> {
    if EXTERNAL_CLIENT.get().is_some() { return Ok(()); }
    anyhow::ensure!(env!("FE_RELEASE") == EXTERNAL_VERSION, "External client pin does not match launcher version");
    let dir = setup::app_data_dir().ok_or_else(|| anyhow::anyhow!("Application data folder unavailable"))?
        .join("blacklistfix-client");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("uplay_r1_loader-{EXTERNAL_VERSION}.dll"));
    let data = match read_external_client(&path) {
        Some(data) => data,
        None => {
            tracing::info!("Downloading official 5th Echelon client {EXTERNAL_VERSION}");
            crate::updater::download_exact_client(EXTERNAL_VERSION, &path)?;
            read_external_client(&path).ok_or_else(|| anyhow::anyhow!("Official client does not match the pinned size and SHA-256"))?
        }
    };
    let _ = EXTERNAL_CLIENT.set(data);
    tracing::info!("Verified official external client {EXTERNAL_VERSION}");
    Ok(())
}

/// A missing or invalid external file never counts as an installed client.
#[cfg(all(test, feature = "external-client"))]
mod external_client_tests {
    #[test]
    fn wrong_or_missing_payload_is_rejected() {
        assert!(!super::exact_external_client(b""));
        assert!(!super::exact_external_client(b"MZ"));
        assert!(!super::exact_external_client(&vec![0; super::EXTERNAL_SIZE as usize]));
    }
}

/// The bundled DLL's version, as shown to players.
pub const BUNDLED_VERSION: Option<&str> = option_env!("HOOKS_VERSION");
