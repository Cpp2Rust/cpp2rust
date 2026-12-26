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
pub use member_ptr::DataMemberPointer;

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
    CopyableUnsafe, Cpp17CopyInsertable, Cpp17CopyInsertableUnsafe, Cpp17DefaultInsertable,
    Cpp17DefaultInsertableUnsafe, Cpp17EmplaceConstructible, Cpp17EmplaceConstructibleUnsafe,
    Cpp17Erasable, Cpp17ErasableUnsafe, Cpp17MoveInsertable, Cpp17MoveInsertableUnsafe,
    DefaultConstructible, DefaultConstructibleUnsafe, DefaultInitializable,
    DefaultInitializableUnsafe, Movable, MovableUnsafe, MoveAssignable, MoveAssignableUnsafe,
    MoveConstructible, MoveConstructibleUnsafe, Swappable, SwappableUnsafe,
    TriviallyCopyAssignable, TriviallyCopyAssignableUnsafe, TriviallyCopyConstructible,
    TriviallyCopyConstructibleUnsafe, TriviallyCopyable, TriviallyCopyableUnsafe,
    TriviallyDefaultConstructible, TriviallyDefaultConstructibleUnsafe, TriviallyMoveAssignable,
    TriviallyMoveAssignableUnsafe, TriviallyMoveConstructible, TriviallyMoveConstructibleUnsafe,
    ValueInitialization, ValueInitializationUnsafe,
};

mod type_traits;
pub use type_traits::{
    BoolConstant, Conditional, Conjunction, Decay, DecayT, Disjunction, FalseType,
    IsCopyConstructible, IsNothrowMoveConstructible, IsThreeWayComparable, MoveIfNoexceptType,
    MoveIfNoexceptTypeUnsafe, Negation, TrueType, move_if_noexcept, move_if_noexcept_unsafe,
};

mod cmp;
pub use cmp::*;

mod reference;
pub use reference::*;

mod conversion;
pub use conversion::{
    AssignableFrom, AssignableFromUnsafe, BooleanTestable, BooleanTestableUnsafe,
    ConstructibleFrom, ConstructibleFromUnsafe, Constructor, ConstructorUnsafe, ConversionFunction,
    ConversionFunctionUnsafe, ConvertibleTo, ConvertibleToUnsafe, OverloadMarker,
};

mod initialization;
pub use initialization::{ZeroInitialization, ZeroInitializationUnsafe};

mod swap;
pub use swap::{
    copy_constructed, copy_constructed_unsafe, move_constructed, move_constructed_unsafe, swap,
    swap_unsafe,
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
pub use object::{DestroyGuard, DestroyGuardUnsafe};
// Used by object! and object_unsafe!.
#[doc(hidden)]
pub mod __object {
    pub use crate::object::*;
}

mod invocable;
pub use invocable::{
    BinaryPredicate, BinaryPredicateUnsafe, Invocable, InvocableUnsafe, Predicate, PredicateUnsafe,
};

mod inc_dec;
pub use inc_dec::*;

mod operators;
pub use operators::*;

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
    ByteRepr, CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe,
    CppRecord, CppRecordUnsafe, DefaultConstructible, DefaultConstructibleUnsafe, Destructible,
    DestructibleUnsafe, FnPtrArg, Memberwise, MemberwiseUnsafe, MoveAssignable,
    MoveAssignableUnsafe, MoveConstructible, MoveConstructibleUnsafe, Record, Swappable,
    SwappableUnsafe, Trivial, TrivialUnsafe, TriviallyCopyable, TriviallyCopyableUnsafe,
    TriviallyDefaultConstructible, TriviallyDefaultConstructibleUnsafe, TriviallyDestructible,
    TriviallyDestructibleUnsafe, TypeTraits, VaArg, ZeroInitialization, ZeroInitializationUnsafe,
    assign, assign_unsafe, goto, goto_block, lambda, lambda_unsafe, operators, operators_unsafe,
    switch, temporary, temporary_unsafe,
};

// The unsafe model's names, without the Unsafe suffix that tells them apart
// from those of the refcount model. The translated code of the unsafe model
// uses them, so that it reads like that of the refcount model.
#[allow(clippy::unsafe_removed_from_name)]
pub mod unsafe_model {
    pub use crate::AdditionAssignmentUnsafe as AdditionAssignment;
    pub use crate::AdditionUnsafe as Addition;
    pub use crate::AddressOfUnsafe as AddressOf;
    pub use crate::AllocatorTraitsUnsafe as AllocatorTraits;
    pub use crate::AllocatorsEqualUnsafe as AllocatorsEqual;
    pub use crate::AssignableFromUnsafe as AssignableFrom;
    pub use crate::BidirectionalIteratorUnsafe as BidirectionalIterator;
    pub use crate::BinaryPredicateUnsafe as BinaryPredicate;
    pub use crate::BitwiseAndAssignmentUnsafe as BitwiseAndAssignment;
    pub use crate::BitwiseAndUnsafe as BitwiseAnd;
    pub use crate::BitwiseNotUnsafe as BitwiseNot;
    pub use crate::BitwiseOrAssignmentUnsafe as BitwiseOrAssignment;
    pub use crate::BitwiseOrUnsafe as BitwiseOr;
    pub use crate::BitwiseXorAssignmentUnsafe as BitwiseXorAssignment;
    pub use crate::BitwiseXorUnsafe as BitwiseXor;
    pub use crate::BooleanTestableUnsafe as BooleanTestable;
    pub use crate::BrotliDecoderCreateInstance_unsafe as BrotliDecoderCreateInstance;
    pub use crate::BrotliDecoderDecompress_unsafe as BrotliDecoderDecompress;
    pub use crate::BrotliDecoderDecompressStream_unsafe as BrotliDecoderDecompressStream;
    pub use crate::BrotliDecoderDestroyInstance_unsafe as BrotliDecoderDestroyInstance;
    pub use crate::BrotliDecoderGetErrorCode_unsafe as BrotliDecoderGetErrorCode;
    pub use crate::BrotliDecoderTakeOutput_unsafe as BrotliDecoderTakeOutput;
    pub use crate::BrotliEncoderCompress_unsafe as BrotliEncoderCompress;
    pub use crate::ByteRepr;
    pub use crate::ClassMemberAccessUnsafe as ClassMemberAccess;
    pub use crate::CommaUnsafe as Comma;
    pub use crate::ConstructibleFromUnsafe as ConstructibleFrom;
    pub use crate::ConstructorUnsafe as Constructor;
    pub use crate::ConversionFunctionUnsafe as ConversionFunction;
    pub use crate::ConvertibleToUnsafe as ConvertibleTo;
    pub use crate::CopyAssignableUnsafe as CopyAssignable;
    pub use crate::CopyConstructibleUnsafe as CopyConstructible;
    pub use crate::CopyableUnsafe as Copyable;
    pub use crate::Cpp17AllocatorConstructUnsafe as Cpp17AllocatorConstruct;
    pub use crate::Cpp17AllocatorDestroyUnsafe as Cpp17AllocatorDestroy;
    pub use crate::Cpp17AllocatorUnsafe as Cpp17Allocator;
    pub use crate::Cpp17CopyInsertableUnsafe as Cpp17CopyInsertable;
    pub use crate::Cpp17DefaultInsertableUnsafe as Cpp17DefaultInsertable;
    pub use crate::Cpp17EmplaceConstructibleUnsafe as Cpp17EmplaceConstructible;
    pub use crate::Cpp17EqualityComparableUnsafe as Cpp17EqualityComparable;
    pub use crate::Cpp17ErasableUnsafe as Cpp17Erasable;
    pub use crate::Cpp17MoveInsertableUnsafe as Cpp17MoveInsertable;
    pub use crate::CppBidirectionalIteratorUnsafe as CppBidirectionalIterator;
    pub use crate::CppForwardIteratorUnsafe as CppForwardIterator;
    pub use crate::CppInputIteratorUnsafe as CppInputIterator;
    pub use crate::CppIteratorUnsafe as CppIterator;
    pub use crate::CppOutputIteratorUnsafe as CppOutputIterator;
    pub use crate::CppRandomAccessIteratorUnsafe as CppRandomAccessIterator;
    pub use crate::CppRecordUnsafe as CppRecord;
    pub use crate::CvUnsafe as Cv;
    pub use crate::CxxAllocatorUnsafe as CxxAllocator;
    pub use crate::CxxInitializerListUnsafe as CxxInitializerList;
    pub use crate::CxxVectorUnsafe as CxxVector;
    pub use crate::DefaultConstructibleUnsafe as DefaultConstructible;
    pub use crate::DefaultInitializableUnsafe as DefaultInitializable;
    pub use crate::DestroyGuardUnsafe as DestroyGuard;
    pub use crate::DestructibleUnsafe as Destructible;
    pub use crate::DivisionAssignmentUnsafe as DivisionAssignment;
    pub use crate::DivisionUnsafe as Division;
    pub use crate::EqualityComparableUnsafe as EqualityComparable;
    pub use crate::EqualityComparableWithUnsafe as EqualityComparableWith;
    pub use crate::GreaterEqualComparableUnsafe as GreaterEqualComparable;
    pub use crate::GreaterThanComparableUnsafe as GreaterThanComparable;
    pub use crate::IndirectionUnsafe as Indirection;
    pub use crate::InvocableUnsafe as Invocable;
    pub use crate::IteratorUnsafe as Iterator;
    pub use crate::LeftShiftAssignmentUnsafe as LeftShiftAssignment;
    pub use crate::LeftShiftUnsafe as LeftShift;
    pub use crate::LessEqualComparableUnsafe as LessEqualComparable;
    pub use crate::LessThanComparableUnsafe as LessThanComparable;
    pub use crate::LogicalAndUnsafe as LogicalAnd;
    pub use crate::LogicalNotUnsafe as LogicalNot;
    pub use crate::LogicalOrUnsafe as LogicalOr;
    pub use crate::LvalueRefUnsafe as LvalueRef;
    pub use crate::MapNodeUnsafe as MapNode;
    pub use crate::MapUnsafe as Map;
    pub use crate::MemberwiseUnsafe as Memberwise;
    pub use crate::MovableUnsafe as Movable;
    pub use crate::MoveAssignableUnsafe as MoveAssignable;
    pub use crate::MoveConstructibleUnsafe as MoveConstructible;
    pub use crate::MoveIfNoexceptTypeUnsafe as MoveIfNoexceptType;
    pub use crate::MultiplicationAssignmentUnsafe as MultiplicationAssignment;
    pub use crate::MultiplicationUnsafe as Multiplication;
    pub use crate::NotEqualComparableUnsafe as NotEqualComparable;
    pub use crate::ParameterObjectUnsafe as ParameterObject;
    pub use crate::PartiallyOrderedWithUnsafe as PartiallyOrderedWith;
    pub use crate::PointerToMemberUnsafe as PointerToMember;
    pub use crate::PostfixDecrementUnsafe as PostfixDecrement;
    pub use crate::PostfixIncrementUnsafe as PostfixIncrement;
    pub use crate::PredicateUnsafe as Predicate;
    pub use crate::PrefixDecrementUnsafe as PrefixDecrement;
    pub use crate::PrefixIncrementUnsafe as PrefixIncrement;
    pub use crate::PropagateCopyAssignmentUnsafe as PropagateCopyAssignment;
    pub use crate::PropagateMoveAssignmentUnsafe as PropagateMoveAssignment;
    pub use crate::PropagateSwapUnsafe as PropagateSwap;
    pub use crate::RandomAccessIteratorUnsafe as RandomAccessIterator;
    pub use crate::RangeAssignmentUnsafe as RangeAssignment;
    pub use crate::RangeInsertionUnsafe as RangeInsertion;
    pub use crate::RemainderAssignmentUnsafe as RemainderAssignment;
    pub use crate::RemainderUnsafe as Remainder;
    pub use crate::RightShiftAssignmentUnsafe as RightShiftAssignment;
    pub use crate::RightShiftUnsafe as RightShift;
    pub use crate::RvalueRefUnsafe as RvalueRef;
    pub use crate::SubscriptingUnsafe as Subscripting;
    pub use crate::SubtractionAssignmentUnsafe as SubtractionAssignment;
    pub use crate::SubtractionUnsafe as Subtraction;
    pub use crate::SwappableUnsafe as Swappable;
    pub use crate::SynthThreeWayResultUnsafe as SynthThreeWayResult;
    pub use crate::SynthThreeWayUnsafe as SynthThreeWay;
    pub use crate::ThreeWayComparableUnsafe as ThreeWayComparable;
    pub use crate::ThreeWayComparableWithUnsafe as ThreeWayComparableWith;
    pub use crate::TotallyOrderedUnsafe as TotallyOrdered;
    pub use crate::TotallyOrderedWithUnsafe as TotallyOrderedWith;
    pub use crate::TrivialUnsafe as Trivial;
    pub use crate::TriviallyCopyAssignableUnsafe as TriviallyCopyAssignable;
    pub use crate::TriviallyCopyConstructibleUnsafe as TriviallyCopyConstructible;
    pub use crate::TriviallyCopyableUnsafe as TriviallyCopyable;
    pub use crate::TriviallyDefaultConstructibleUnsafe as TriviallyDefaultConstructible;
    pub use crate::TriviallyDestructibleUnsafe as TriviallyDestructible;
    pub use crate::TriviallyMoveAssignableUnsafe as TriviallyMoveAssignable;
    pub use crate::TriviallyMoveConstructibleUnsafe as TriviallyMoveConstructible;
    pub use crate::UnaryMinusUnsafe as UnaryMinus;
    pub use crate::UnaryPlusUnsafe as UnaryPlus;
    pub use crate::ValueInitializationUnsafe as ValueInitialization;
    pub use crate::VectorBoolIteratorUnsafe as VectorBoolIterator;
    pub use crate::VectorBoolReferenceUnsafe as VectorBoolReference;
    pub use crate::WeaklyEqualityComparableWithUnsafe as WeaklyEqualityComparableWith;
    pub use crate::ZeroInitializationUnsafe as ZeroInitialization;
    pub use crate::assign_unsafe as assign;
    pub use crate::c_calloc_unsafe as c_calloc;
    pub use crate::c_fread_unsafe as c_fread;
    pub use crate::c_free_unsafe as c_free;
    pub use crate::c_fwrite_unsafe as c_fwrite;
    pub use crate::c_malloc_unsafe as c_malloc;
    pub use crate::c_realloc_unsafe as c_realloc;
    pub use crate::c_stderr_unsafe as c_stderr;
    pub use crate::c_stderr_var_unsafe as c_stderr_var;
    pub use crate::c_stdin_unsafe as c_stdin;
    pub use crate::c_stdin_var_unsafe as c_stdin_var;
    pub use crate::c_stdout_unsafe as c_stdout;
    pub use crate::c_stdout_var_unsafe as c_stdout_var;
    pub use crate::c_strdup_unsafe as c_strdup;
    pub use crate::cerr_unsafe as cerr;
    pub use crate::cin_unsafe as cin;
    pub use crate::copy_constructed_unsafe as copy_constructed;
    pub use crate::cout_unsafe as cout;
    pub use crate::cpp_move_unsafe as cpp_move;
    pub use crate::cpp2rust_errno_unsafe as cpp2rust_errno;
    pub use crate::deque_emplace_back_unsafe as deque_emplace_back;
    pub use crate::lambda_unsafe as lambda;
    pub use crate::map_emplace_constructed_unsafe as map_emplace_constructed;
    pub use crate::move_constructed_unsafe as move_constructed;
    pub use crate::move_if_noexcept_unsafe as move_if_noexcept;
    pub use crate::new_object_unsafe as new_object;
    pub use crate::object_unsafe as object;
    pub use crate::operators_unsafe as operators;
    pub use crate::stable_sort_unsafe as stable_sort;
    pub use crate::swap_unsafe as swap;
    pub use crate::temporary_unsafe as temporary;
    pub use crate::*;
}
