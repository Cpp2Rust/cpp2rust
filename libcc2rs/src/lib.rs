// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

extern crate self as libcc2rs;

mod reinterpret;
pub use reinterpret::ByteRepr;

mod rc;
pub use rc::*;

mod escape;

mod field;
pub use field::{ArrayElem, ElemPlace, FieldPlace, FieldPtr, IndexPlace, Place, Record, VecElem};
// Used by #[derive(Record)] and size_of_field!.
#[doc(hidden)]
pub mod __field {
    pub use crate::field::{
        LenLeaf, LenOf, LenRecord, LenSlice, Locate, LocateLeaf, LocateLeafMut, LocateMut,
        LocateRecord, LocateRecordMut, min_offset, size_of_pointee,
    };
}

mod member_ptr;

mod cstr;
pub use cstr::CChar;

mod void;
pub use void::*;

mod ptr_dyn;
pub use ptr_dyn::*;

include!(concat!(env!("OUT_DIR"), "/rule_shims.rs"));

mod fn_ptr_arg;
pub use fn_ptr_arg::{ArgRepr, FnPtrArg, record_from_repr};

mod fn_ptr;
pub use fn_ptr::{FnPtr, Generic};

mod capture;
pub use capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};

mod constructor;
pub use constructor::{
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe, Copyable,
    CopyableUnsafe, DefaultConstructible, DefaultConstructibleUnsafe, DefaultInitializable,
    DefaultInitializableUnsafe, Movable, MovableUnsafe, MoveAssignable, MoveAssignableUnsafe,
    MoveConstructible, MoveConstructibleUnsafe, Swappable, SwappableUnsafe,
    TriviallyCopyAssignable, TriviallyCopyAssignableUnsafe, TriviallyCopyConstructible,
    TriviallyCopyConstructibleUnsafe, TriviallyCopyable, TriviallyCopyableUnsafe,
    TriviallyDefaultConstructible, TriviallyDefaultConstructibleUnsafe, TriviallyMoveAssignable,
    TriviallyMoveAssignableUnsafe, TriviallyMoveConstructible, TriviallyMoveConstructibleUnsafe,
};

mod cmp;
pub use cmp::*;

mod reference;
pub use reference::*;

mod conversion;
pub mod overload;
pub use conversion::{Constructor, ConstructorUnsafe};
pub use overload::{
    ConstructibleFrom, ConstructibleFromUnsafe, Conversions, ConversionsUnsafe, ConvertibleTo,
    ConvertibleToUnsafe,
};

mod initialization;
pub use initialization::{ZeroInitialization, ZeroInitializationUnsafe};

mod swap;
pub use swap::{
    copy_constructed, copy_constructed_unsafe, move_constructed, move_constructed_unsafe,
    swap_by_move, swap_by_move_unsafe,
};
// Used by cpp_move! and cpp_move_unsafe!.
#[doc(hidden)]
pub mod __swap {
    pub use crate::swap::*;
}
// Used by lambda! and lambda_unsafe!.
#[doc(hidden)]
pub mod __capture {
    pub use crate::capture::{
        Capture, CaptureUnsafe, CopyClone, CopyCloneUnsafe, CopyCtor, CopyCtorUnsafe, CopyLambda,
        CopyLambdaUnsafe, CopyNone, CopyNoneUnsafe, DestroyElems, DestroyNone, DestroyNoneUnsafe,
        DestroyWithDtor, DestroyWithDtorUnsafe, MoveClone, MoveCloneUnsafe, MoveNone,
        MoveNoneUnsafe, MoveWithCtor, MoveWithCtorUnsafe,
    };
}

mod object;
// Used by object! and object_unsafe!.
#[doc(hidden)]
pub mod __object {
    pub use crate::object::*;
}

mod callable;
pub use callable::*;

mod inc_dec;
pub use inc_dec::*;

mod rules;
pub use rules::*;

mod io;
pub use io::*;

mod alloc;
pub use alloc::*;

mod iterators;
pub use iterators::*;

mod compat;
pub use compat::*;

mod va_args;
pub use va_args::*;

mod fd;
pub use fd::*;

mod static_storage;
pub use static_storage::*;

mod format;
pub use format::*;

pub use libcc2rs_macros::{
    ByteRepr, Conversions, ConversionsUnsafe, CopyAssignable, CopyAssignableUnsafe,
    CopyConstructible, CopyConstructibleUnsafe, Copyable, CopyableUnsafe, DefaultConstructible,
    DefaultConstructibleUnsafe, DefaultInitializable, DefaultInitializableUnsafe, Destructible,
    DestructibleUnsafe, FnPtrArg, LessThanComparable, LessThanComparableUnsafe, Memberwise,
    MemberwiseUnsafe, Movable, MovableUnsafe, MoveAssignable, MoveAssignableUnsafe,
    MoveConstructible, MoveConstructibleUnsafe, PartiallyOrderedWith, PartiallyOrderedWithUnsafe,
    Record, Swappable, SwappableUnsafe, TriviallyCopyable, TriviallyCopyableUnsafe,
    TriviallyDefaultConstructible, TriviallyDefaultConstructibleUnsafe, VaArg, ZeroInitialization,
    ZeroInitializationUnsafe, assign, assign_unsafe, goto, goto_block, lambda, lambda_unsafe,
    switch,
};
