//! What `devflow update` decides without touching anything: which package, which version.

/// Where the releases of devflow are.
pub const REPOSITORY: &str = "https://github.com/yildizib/dev-workflow-kit";

/// The name that the packages give to a platform, or `None` for a platform without a package.
pub fn target(system: &str, machine: &str) -> Option<&'static str> {
    match (system, machine) {
        ("Darwin", "arm64") => Some("macos_arm64"),
        ("Linux", "x86_64" | "amd64") => Some("linux_x64"),
        _ => None,
    }
}

/// The file name of the package of a version for a target.
pub fn package_name(version: &str, target: &str) -> String {
    format!("devflow-{version}-{target}.tar.gz")
}

/// The version that a release address ends with: `.../releases/tag/v1.2.0` gives `1.2.0`.
pub fn version_of_release_address(address: &str) -> Option<String> {
    let version = address.trim().rsplit_once("/v")?.1;
    numbers(version).map(|_| version.to_owned())
}

fn numbers(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.').map(|part| part.parse::<u64>().ok());
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

/// Whether `candidate` is a higher version than `current`; a version that is not three numbers
/// is never higher.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (numbers(candidate), numbers(current)) {
        (Some(candidate), Some(current)) => candidate > current,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e10_t01_c1_the_platforms_with_a_package_and_the_name_of_it() {
        assert_eq!(target("Darwin", "arm64"), Some("macos_arm64"));
        assert_eq!(target("Linux", "x86_64"), Some("linux_x64"));
        assert_eq!(target("Linux", "aarch64"), None);
        assert_eq!(target("Darwin", "x86_64"), None);
        assert_eq!(
            package_name("1.2.0", "linux_x64"),
            "devflow-1.2.0-linux_x64.tar.gz"
        );
    }

    #[test]
    fn e10_t01_c1_the_version_is_read_from_the_address_of_the_release() {
        let tag = "https://github.com/yildizib/dev-workflow-kit/releases/tag/v0.3.0\n";
        assert_eq!(version_of_release_address(tag).as_deref(), Some("0.3.0"));
        for address in [
            "https://github.com/x/y/releases",
            "https://x/tag/v1.2",
            "https://x/tag/vlatest",
        ] {
            assert_eq!(version_of_release_address(address), None, "{address}");
        }
    }

    #[test]
    fn e10_t01_c2_a_version_is_newer_only_when_a_number_is_higher() {
        assert!(is_newer("0.3.0", "0.2.9"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(is_newer("0.10.0", "0.9.0"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.1.9", "0.2.0"));
        assert!(!is_newer("next", "0.2.0"));
    }
}
