#![doc = include_str!("../readme.md")]

// The framework is linked only where it exists; the declarations themselves are
// portable.
#[cfg_attr(target_os = "macos", link(name = "Accelerate", kind = "framework"))]
unsafe extern "C" {}

pub const CRATE_NAME: &str = "rstsr-accelerate-ffi";
pub const LIB_NAME: &str = "ACCELERATE"; // for code, e.g. "ACCELERATE"
pub const LIB_NAME_SHOW: &str = "Accelerate"; // for display, e.g. "Accelerate"
pub const LIB_NAME_LINK: &str = "Accelerate"; // for linking, e.g. "Accelerate"

#[cfg(feature = "dynamic_loading")]
pub(crate) mod get_lib_candidates {
    use super::*;

    pub(crate) fn get_lib_candidates() -> Vec<String> {
        let mut candidates = vec![];

        // user defined candidates
        for paths in [format!("RSTSR_DYLOAD_{LIB_NAME}").as_str(), "RSTSR_DYLOAD"] {
            if let Ok(path) = std::env::var(paths) {
                candidates.extend(path.split(":").map(|s| s.to_string()).collect::<Vec<_>>());
            }
        }

        // the framework ships with macOS; these are the paths its library is
        // visible at
        candidates.extend(
            [
                "/System/Library/Frameworks/Accelerate.framework/Versions/A/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Versions/Current/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/vecLib",
                "/System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/Versions/A/vecLib",
            ]
            .map(|s| s.to_string()),
        );
        candidates
    }
}

#[cfg(feature = "blas")]
pub mod blas;
#[cfg(feature = "cblas")]
pub mod cblas;
#[cfg(feature = "lapack")]
pub mod lapack;
#[cfg(feature = "thread_api")]
pub mod thread_api;
