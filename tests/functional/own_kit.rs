use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use devflow::adapters::agents;
use devflow::core::kit;

/// The configuration and the documents belong to the project; everything else is ours.
#[test]
fn e02_t07_c1_the_kit_of_this_repository_is_the_one_that_init_writes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let guides = agents::guide_files();
    let files = kit::new_project(&guides);
    for path in kit::files(&guides) {
        let file = files.iter().find(|file| file.path == path).unwrap();
        let text = fs::read_to_string(root.join(path)).unwrap();
        match kit::with_devflow(path, &text, &guides) {
            // Shared with the project: putting our part in once more changes nothing.
            Some(expected) => assert_eq!(expected.as_ref(), Ok(&text), "{path}"),
            None => assert_eq!(text, file.text, "{path}"),
        }
        let mode = fs::metadata(root.join(path)).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0, "{path}");
    }
}
