// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyAssignable, CopyConstructible, MoveAssignable, MoveConstructible, Record,
    ZeroInitialization, size_of_field,
};
use std::cell::Cell;
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(size_of::<::libc::dirent>())]
pub struct Dirent {
    #[offset(offset_of!(::libc::dirent, d_ino))]
    pub d_ino: u64,
    #[cfg_attr(target_os = "linux", offset(offset_of!(::libc::dirent, d_off)))]
    #[cfg_attr(target_os = "macos", offset(offset_of!(::libc::dirent, d_seekoff)))]
    pub d_off: i64,
    #[offset(offset_of!(::libc::dirent, d_reclen))]
    pub d_reclen: u16,
    #[offset(offset_of!(::libc::dirent, d_type))]
    pub d_type: u8,
    #[offset(offset_of!(::libc::dirent, d_name))]
    #[byte_size(size_of_field!(::libc::dirent, d_name))]
    #[array_len(size_of_field!(::libc::dirent, d_name))]
    pub d_name: Box<[i8]>,
}

impl Default for Dirent {
    fn default() -> Self {
        Self {
            d_ino: 0,
            d_off: 0,
            d_reclen: 0,
            d_type: 0,
            d_name: vec![0i8; size_of_field!(::libc::dirent, d_name)].into_boxed_slice(),
        }
    }
}

impl Dirent {
    pub fn from_entry(ino: u64, name: &[u8], d_type: u8) -> Self {
        let mut de = Dirent {
            d_ino: ino,
            d_type,
            ..Dirent::default()
        };
        {
            let nm = &mut de.d_name;
            let n = name.len().min(nm.len() - 1);
            for (d, &c) in nm.iter_mut().zip(&name[..n]) {
                *d = c as i8;
            }
            nm[n] = 0;
        }
        de
    }
}

pub struct CDir {
    pub entries: Vec<(u64, Vec<u8>, u8)>,
    pub pos: Cell<usize>,
}

impl CDir {
    pub fn from_dir(dir: nix::dir::Dir) -> Self {
        let mut entries: Vec<(u64, Vec<u8>, u8)> = Vec::new();
        for ent in dir.into_iter().flatten() {
            let ty = match ent.file_type() {
                Some(nix::dir::Type::Fifo) => ::libc::DT_FIFO,
                Some(nix::dir::Type::CharacterDevice) => ::libc::DT_CHR,
                Some(nix::dir::Type::Directory) => ::libc::DT_DIR,
                Some(nix::dir::Type::BlockDevice) => ::libc::DT_BLK,
                Some(nix::dir::Type::File) => ::libc::DT_REG,
                Some(nix::dir::Type::Symlink) => ::libc::DT_LNK,
                Some(nix::dir::Type::Socket) => ::libc::DT_SOCK,
                None => ::libc::DT_UNKNOWN,
            };
            entries.push((ent.ino(), ent.file_name().to_bytes().to_vec(), ty));
        }
        Self {
            entries,
            pos: Cell::new(0),
        }
    }
}

impl ByteRepr for CDir {}

impl ByteRepr for ::libc::dirent {}

crate::constructor::impl_trivial_copy_move!(
    ::libc::dirent,
);
