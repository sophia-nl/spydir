use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone)]
pub struct CommonFile {
    pub md5: String,
    pub mtime: String,
    pub relpath: String,
}

#[derive(Clone)]
pub struct EmptyDir {
    pub relpath: String,
}

impl Display for CommonFile {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{} {} {}", self.mtime, self.md5, self.relpath)
    }
}

impl Display for EmptyDir {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "               empty_directory                {}",
            self.relpath
        )
    }
}

pub trait ToCommonFile {
    fn to_common_file(&self) -> CommonFile;
}

impl ToCommonFile for String {
    fn to_common_file(&self) -> CommonFile {
        CommonFile {
            md5: self.get(13..45).unwrap().to_string(),
            mtime: self.get(..12).unwrap().to_string(),
            relpath: self.get(46..).unwrap().to_string(),
        }
    }
}

pub trait ToEmptyDir {
    fn to_empty_dir(&self) -> EmptyDir;
}

impl ToEmptyDir for String {
    fn to_empty_dir(&self) -> EmptyDir {
        EmptyDir {
            relpath: self.get(46..).unwrap().to_string(),
        }
    }
}
