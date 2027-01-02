use std::cell::RefCell;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::port::InboundWadPort;

/// A WAD file on disk.
pub struct WadFileAdapter {
    path: PathBuf,
    // reading moves the file position
    file: RefCell<File>,
}

impl WadFileAdapter {
    pub fn open(path: &Path) -> io::Result<WadFileAdapter> {
        Ok(WadFileAdapter { path: path.to_owned(), file: RefCell::new(File::open(path)?) })
    }
}

impl InboundWadPort for WadFileAdapter {
    fn name(&self) -> String {
        self.path.display().to_string()
    }

    fn read_at(&self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
        let mut file = self.file.borrow_mut();
        file.seek(SeekFrom::Start(position))?;
        let mut count = 0;
        while count < buffer.len() {
            match file.read(&mut buffer[count..]) {
                Ok(0) => break,
                Ok(n) => count += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(count)
    }
}
