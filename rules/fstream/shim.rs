// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ByteRepr;

impl ByteRepr for std::fs::File {}

// TODO: close the file; this destructor does nothing.
impl crate::Destructible for std::fs::File {
    fn destroy(self: crate::LvalueRef<Self>) {}
}

// TODO: close the file; this destructor does nothing.
impl crate::DestructibleUnsafe for std::fs::File {
    unsafe fn destroy(self: crate::LvalueRefUnsafe<Self>) {}
}
