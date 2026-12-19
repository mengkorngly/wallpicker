use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::Result,
    path::Path,
};

#[derive(Debug)]
pub enum Instance {
    First(File),
    AlreadyRunning,
}

impl Instance {
    pub fn claim(path: &Path) -> Result<Self> {
        assert_eq!(
            path.extension(),
            Some("lock".as_ref()),
            "Must be `.lock` extension"
        );

        fs::create_dir_all(path.parent().expect("lock path has a parent"))?;

        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(path)?;

        match file.try_lock() {
            Ok(()) => Ok(Self::First(file)),
            Err(TryLockError::WouldBlock) => Ok(Self::AlreadyRunning),
            Err(TryLockError::Error(e)) => Err(e),
        }
    }
}
