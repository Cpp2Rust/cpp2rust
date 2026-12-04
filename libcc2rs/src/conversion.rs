// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::rc::Ptr;

pub trait Constructor<Args>: Destructible {
    fn constructor(this: Ptr<Self>, args: Args);
}

pub trait ConstructorUnsafe<Args>: DestructibleUnsafe {
    /// # Safety
    /// `self` is storage for an object, and `args` refer to live objects.
    unsafe fn constructor(this: *mut Self, args: Args);
}

#[macro_export]
macro_rules! cpp_type {
    ($cpp:literal, $rust:ty) => {
        $rust
    };
}
