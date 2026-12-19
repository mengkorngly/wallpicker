use std::assert_matches;

use tempfile::tempdir;
use wallpicker::instance::Instance;

#[test]
#[should_panic(expected = "Must be `.lock` extension")]
fn extension_panic() {
    let src = tempdir().unwrap();

    let _instance = Instance::claim(src.path());
}

#[test]
fn first_claim() {
    let src = tempdir().unwrap();

    let instance = Instance::claim(&src.path().join("something.lock")).unwrap();

    assert_matches!(instance, Instance::First(..));
}

#[test]
fn second_claim_blocked() {
    let src = tempdir().unwrap();

    let first = Instance::claim(&src.path().join("something.lock")).unwrap();

    assert_matches!(first, Instance::First(..));

    let second = Instance::claim(&src.path().join("something.lock")).unwrap();

    assert_matches!(second, Instance::AlreadyRunning);
}

#[test]
fn released_on_drop() {
    let src = tempdir().unwrap();

    {
        let first = Instance::claim(&src.path().join("something.lock")).unwrap();

        assert_matches!(first, Instance::First(..));
    }

    let new_first = Instance::claim(&src.path().join("something.lock")).unwrap();

    assert_matches!(new_first, Instance::First(..));
}

#[test]
fn create_missing_dir() {
    let src = tempdir().unwrap();

    let first = Instance::claim(&src.path().join("parent/something.lock")).unwrap();

    assert_matches!(first, Instance::First(..));
}
