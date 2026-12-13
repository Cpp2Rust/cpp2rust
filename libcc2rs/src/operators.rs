// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

use crate::ZeroInitializationUnsafe;
use crate::rc::Ptr;
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe, RemoveCvref};
use crate::reinterpret::ByteRepr;

macro_rules! operand {
    (const $ty:ty) => { LvalueRef<Const<$ty>> };
    (mut $ty:ty) => { LvalueRef<$ty> };
}

macro_rules! operand_unsafe {
    (const $ty:ty) => { LvalueRefUnsafe<Const<$ty>> };
    (mut $ty:ty) => { LvalueRefUnsafe<$ty> };
}

macro_rules! unary_operator {
    ($($name:ident, $name_unsafe:ident, $method:ident, $result:ident, $this:ident, $kind:ident;)*) => {$(
        unary_operator!(@trait $kind $name, $name_unsafe, $method, $result, $this);
    )*};
    (@trait slot $name:ident, $name_unsafe:ident, $method:ident, $result:ident, $this:ident) => {
        pub trait $name<L: RemoveCvref<Type = Self> = operand!($this Self)>: ByteRepr + Sized {
            type $result: ByteRepr;

            fn $method(__return: Ptr<Self::$result>, this: L);
        }

        pub trait $name_unsafe<L: RemoveCvref<Type = Self> = operand_unsafe!($this Self)>:
            ZeroInitializationUnsafe + Sized {
            type $result;

            unsafe fn $method(__return: *mut Self::$result, this: L);
        }
    };
}

unary_operator!(
    Indirection, IndirectionUnsafe, indirection, IndirectionResult, const, slot;
    ClassMemberAccess, ClassMemberAccessUnsafe, class_member_access, ClassMemberAccessResult, const,
        slot;
    AddressOf, AddressOfUnsafe, address_of, AddressOfResult, const, slot;
    UnaryPlus, UnaryPlusUnsafe, unary_plus, UnaryPlusResult, const, slot;
    UnaryMinus, UnaryMinusUnsafe, unary_minus, UnaryMinusResult, const, slot;
    BitwiseNot, BitwiseNotUnsafe, bitwise_not, BitwiseNotResult, const, slot;
    LogicalNot, LogicalNotUnsafe, logical_not, LogicalNotResult, const, slot;
    PrefixIncrement, PrefixIncrementUnsafe, prefix_increment, PrefixIncrementResult, mut, slot;
    PostfixIncrement, PostfixIncrementUnsafe, postfix_increment, PostfixIncrementResult, mut, slot;
    PrefixDecrement, PrefixDecrementUnsafe, prefix_decrement, PrefixDecrementResult, mut, slot;
    PostfixDecrement, PostfixDecrementUnsafe, postfix_decrement, PostfixDecrementResult, mut, slot;
);

// The type of *it, which the converter resolves as C++ does in the bounds of
// rules.
macro_rules! binary_operator {
    ($($name:ident, $name_unsafe:ident, $method:ident, $result:ident, $lhs:ident, $kind:ident;)*) => {$(
        binary_operator!(@trait $kind $name, $name_unsafe, $method, $result, $lhs);
    )*};
    (@trait slot $name:ident, $name_unsafe:ident, $method:ident, $result:ident, $lhs:ident) => {
        pub trait $name<
            U: ByteRepr = Self,
            L: RemoveCvref<Type = Self> = operand!($lhs Self),
            R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
        >: ByteRepr + Sized
        {
            type $result: ByteRepr;

            fn $method(__return: Ptr<Self::$result>, lhs: L, rhs: R);
        }

        pub trait $name_unsafe<
            U: ZeroInitializationUnsafe = Self,
            L: RemoveCvref<Type = Self> = operand_unsafe!($lhs Self),
            R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
        >: ZeroInitializationUnsafe + Sized
        {
            type $result;

            unsafe fn $method(__return: *mut Self::$result, lhs: L, rhs: R);
        }
    };
}

binary_operator!(
    Multiplication, MultiplicationUnsafe, multiplication, MultiplicationResult, const, slot;
    Division, DivisionUnsafe, division, DivisionResult, const, slot;
    Remainder, RemainderUnsafe, remainder, RemainderResult, const, slot;
    Addition, AdditionUnsafe, addition, AdditionResult, const, slot;
    Subtraction, SubtractionUnsafe, subtraction, SubtractionResult, const, slot;
    LeftShift, LeftShiftUnsafe, left_shift, LeftShiftResult, const, slot;
    RightShift, RightShiftUnsafe, right_shift, RightShiftResult, const, slot;
    BitwiseAnd, BitwiseAndUnsafe, bitwise_and, BitwiseAndResult, const, slot;
    BitwiseXor, BitwiseXorUnsafe, bitwise_xor, BitwiseXorResult, const, slot;
    BitwiseOr, BitwiseOrUnsafe, bitwise_or, BitwiseOrResult, const, slot;
    LogicalAnd, LogicalAndUnsafe, logical_and, LogicalAndResult, const, slot;
    LogicalOr, LogicalOrUnsafe, logical_or, LogicalOrResult, const, slot;
    Comma, CommaUnsafe, comma, CommaResult, const, slot;
    PointerToMember, PointerToMemberUnsafe, pointer_to_member, PointerToMemberResult, const,
        slot;
    Subscripting, SubscriptingUnsafe, subscripting, SubscriptingResult, const, slot;
    MultiplicationAssignment, MultiplicationAssignmentUnsafe, multiplication_assignment,
        MultiplicationAssignmentResult, mut, slot;
    DivisionAssignment, DivisionAssignmentUnsafe, division_assignment,
        DivisionAssignmentResult, mut, slot;
    RemainderAssignment, RemainderAssignmentUnsafe, remainder_assignment,
        RemainderAssignmentResult, mut, slot;
    AdditionAssignment, AdditionAssignmentUnsafe, addition_assignment,
        AdditionAssignmentResult, mut, slot;
    SubtractionAssignment, SubtractionAssignmentUnsafe, subtraction_assignment,
        SubtractionAssignmentResult, mut, slot;
    LeftShiftAssignment, LeftShiftAssignmentUnsafe, left_shift_assignment,
        LeftShiftAssignmentResult, mut, slot;
    RightShiftAssignment, RightShiftAssignmentUnsafe, right_shift_assignment,
        RightShiftAssignmentResult, mut, slot;
    BitwiseAndAssignment, BitwiseAndAssignmentUnsafe, bitwise_and_assignment,
        BitwiseAndAssignmentResult, mut, slot;
    BitwiseXorAssignment, BitwiseXorAssignmentUnsafe, bitwise_xor_assignment,
        BitwiseXorAssignmentResult, mut, slot;
    BitwiseOrAssignment, BitwiseOrAssignmentUnsafe, bitwise_or_assignment,
        BitwiseOrAssignmentResult, mut, slot;
);

macro_rules! increment_decrement {
    ($v:ident => $inc:expr, $dec:expr; $(<$($param:ident),*> $ty:ty),*) => {$(
        impl<$($param: ByteRepr),*> PrefixIncrement for $ty {
            type PrefixIncrementResult = LvalueRef<$ty>;

            #[inline]
            fn prefix_increment(__return: Ptr<LvalueRef<$ty>>, this: LvalueRef<$ty>) {
                this.as_pointer().with_mut(|$v: &mut $ty| *$v = $inc);
                __return.write(this);
            }
        }

        impl<$($param: ByteRepr),*> PostfixIncrement for $ty {
            type PostfixIncrementResult = $ty;

            #[inline]
            fn postfix_increment(__return: Ptr<$ty>, this: LvalueRef<$ty>) {
                __return.write(this.as_pointer().with_mut(|$v: &mut $ty| {
                    let new = $inc;
                    std::mem::replace($v, new)
                }));
            }
        }

        impl<$($param: ByteRepr),*> PrefixDecrement for $ty {
            type PrefixDecrementResult = LvalueRef<$ty>;

            #[inline]
            fn prefix_decrement(__return: Ptr<LvalueRef<$ty>>, this: LvalueRef<$ty>) {
                this.as_pointer().with_mut(|$v: &mut $ty| *$v = $dec);
                __return.write(this);
            }
        }

        impl<$($param: ByteRepr),*> PostfixDecrement for $ty {
            type PostfixDecrementResult = $ty;

            #[inline]
            fn postfix_decrement(__return: Ptr<$ty>, this: LvalueRef<$ty>) {
                __return.write(this.as_pointer().with_mut(|$v: &mut $ty| {
                    let new = $dec;
                    std::mem::replace($v, new)
                }));
            }
        }
    )*};
}

macro_rules! increment_decrement_unsafe {
    ($v:ident => $inc:expr, $dec:expr; $(<$($param:ident),*> $ty:ty),*) => {$(
        impl<$($param),*> PrefixIncrementUnsafe for $ty {
            type PrefixIncrementResult = LvalueRefUnsafe<$ty>;

            #[inline]
            unsafe fn prefix_increment(__return: *mut LvalueRefUnsafe<$ty>, this: LvalueRefUnsafe<$ty>) {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                *$v = $inc;
                unsafe { __return.write(this) };
            }
        }

        impl<$($param),*> PostfixIncrementUnsafe for $ty {
            type PostfixIncrementResult = $ty;

            #[inline]
            unsafe fn postfix_increment(__return: *mut $ty, this: LvalueRefUnsafe<$ty>) {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                let new = $inc;
                unsafe { __return.write(std::mem::replace($v, new)) };
            }
        }

        impl<$($param),*> PrefixDecrementUnsafe for $ty {
            type PrefixDecrementResult = LvalueRefUnsafe<$ty>;

            #[inline]
            unsafe fn prefix_decrement(__return: *mut LvalueRefUnsafe<$ty>, this: LvalueRefUnsafe<$ty>) {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                *$v = $dec;
                unsafe { __return.write(this) };
            }
        }

        impl<$($param),*> PostfixDecrementUnsafe for $ty {
            type PostfixDecrementResult = $ty;

            #[inline]
            unsafe fn postfix_decrement(__return: *mut $ty, this: LvalueRefUnsafe<$ty>) {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                let new = $dec;
                unsafe { __return.write(std::mem::replace($v, new)) };
            }
        }
    )*};
}

macro_rules! arithmetic_increment_decrement {
    ($v:ident => $inc:expr, $dec:expr; $($ty:ty),*) => {
        increment_decrement!($v => $inc, $dec; $(<> $ty),*);
        increment_decrement_unsafe!($v => $inc, $dec; $(<> $ty),*);
    };
}

arithmetic_increment_decrement!(
    v => v.wrapping_add(1), v.wrapping_sub(1);
    i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize
);
arithmetic_increment_decrement!(v => *v + 1.0, *v - 1.0; f32, f64);

increment_decrement!(v => v.offset(1), v.offset(-1); <T> Ptr<T>);

increment_decrement_unsafe!(
    v => v.wrapping_offset(1), v.wrapping_offset(-1);
    <T> *mut T, <T> *const T
);

impl<T: ByteRepr> Indirection for Ptr<T> {
    type IndirectionResult = LvalueRef<T>;

    #[inline]
    fn indirection(__return: Ptr<LvalueRef<T>>, this: LvalueRef<Const<Ptr<T>>>) {
        __return.write(LvalueRef::bind(this.as_pointer().with(Ptr::clone)));
    }
}

impl<T: ByteRepr> Subscripting<isize> for Ptr<T> {
    type SubscriptingResult = LvalueRef<T>;

    #[inline]
    fn subscripting(
        __return: Ptr<LvalueRef<T>>,
        lhs: LvalueRef<Const<Ptr<T>>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        __return.write(LvalueRef::bind(
            lhs.as_pointer().with(|p| p.offset(rhs.as_pointer().read())),
        ));
    }
}

impl<T: ByteRepr> Addition<isize> for Ptr<T> {
    type AdditionResult = Ptr<T>;

    #[inline]
    fn addition(
        __return: Ptr<Ptr<T>>,
        lhs: LvalueRef<Const<Ptr<T>>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        __return.write(lhs.as_pointer().with(|p| p.offset(rhs.as_pointer().read())));
    }
}

impl<T: ByteRepr> Addition<Ptr<T>> for isize {
    type AdditionResult = Ptr<T>;

    #[inline]
    fn addition(
        __return: Ptr<Ptr<T>>,
        lhs: LvalueRef<Const<isize>>,
        rhs: LvalueRef<Const<Ptr<T>>>,
    ) {
        __return.write(rhs.as_pointer().with(|p| p.offset(lhs.as_pointer().read())));
    }
}

impl<T: ByteRepr> Subtraction<isize> for Ptr<T> {
    type SubtractionResult = Ptr<T>;

    #[inline]
    fn subtraction(
        __return: Ptr<Ptr<T>>,
        lhs: LvalueRef<Const<Ptr<T>>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        __return.write(
            lhs.as_pointer()
                .with(|p| p.offset(-rhs.as_pointer().read())),
        );
    }
}

impl<T: ByteRepr> Subtraction for Ptr<T> {
    type SubtractionResult = isize;

    #[inline]
    fn subtraction(
        __return: Ptr<isize>,
        lhs: LvalueRef<Const<Ptr<T>>>,
        rhs: LvalueRef<Const<Ptr<T>>>,
    ) {
        let lhs = lhs.as_pointer().with(Ptr::get_offset);
        let rhs = rhs.as_pointer().with(Ptr::get_offset);
        __return.write(lhs as isize - rhs as isize);
    }
}

impl<T: ByteRepr> AdditionAssignment<isize> for Ptr<T> {
    type AdditionAssignmentResult = LvalueRef<Ptr<T>>;

    #[inline]
    fn addition_assignment(
        __return: Ptr<LvalueRef<Ptr<T>>>,
        lhs: LvalueRef<Ptr<T>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|p| *p = p.offset(n));
        __return.write(lhs);
    }
}

impl<T: ByteRepr> SubtractionAssignment<isize> for Ptr<T> {
    type SubtractionAssignmentResult = LvalueRef<Ptr<T>>;

    #[inline]
    fn subtraction_assignment(
        __return: Ptr<LvalueRef<Ptr<T>>>,
        lhs: LvalueRef<Ptr<T>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|p| *p = p.offset(-n));
        __return.write(lhs);
    }
}

macro_rules! raw_pointer_operators {
    ($($ptr:ty => $pointee:ty),*) => {$(
        impl<T> IndirectionUnsafe for $ptr {
            type IndirectionResult = LvalueRefUnsafe<$pointee>;

            #[inline]
            unsafe fn indirection(
                __return: *mut LvalueRefUnsafe<$pointee>,
                this: LvalueRefUnsafe<Const<$ptr>>,
            ) {
                unsafe { __return.write(LvalueRefUnsafe::bind(*this.as_const_ptr())) }
            }
        }

        impl<T> SubscriptingUnsafe<isize> for $ptr {
            type SubscriptingResult = LvalueRefUnsafe<T>;

            #[inline]
            unsafe fn subscripting(
                __return: *mut LvalueRefUnsafe<T>,
                lhs: LvalueRefUnsafe<Const<$ptr>>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) {
                unsafe {
                    __return.write(LvalueRefUnsafe::bind(
                        (*lhs.as_const_ptr()).wrapping_offset(*rhs.as_const_ptr()),
                    ))
                }
            }
        }

        impl<T> AdditionUnsafe<isize> for $ptr {
            type AdditionResult = $ptr;

            #[inline]
            unsafe fn addition(
                __return: *mut $ptr,
                lhs: LvalueRefUnsafe<Const<$ptr>>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) {
                unsafe { __return.write((*lhs.as_const_ptr()).wrapping_offset(*rhs.as_const_ptr())) }
            }
        }

        impl<T> AdditionUnsafe<$ptr> for isize {
            type AdditionResult = $ptr;

            #[inline]
            unsafe fn addition(
                __return: *mut $ptr,
                lhs: LvalueRefUnsafe<Const<isize>>,
                rhs: LvalueRefUnsafe<Const<$ptr>>,
            ) {
                unsafe { __return.write((*rhs.as_const_ptr()).wrapping_offset(*lhs.as_const_ptr())) }
            }
        }

        impl<T> SubtractionUnsafe<isize> for $ptr {
            type SubtractionResult = $ptr;

            #[inline]
            unsafe fn subtraction(
                __return: *mut $ptr,
                lhs: LvalueRefUnsafe<Const<$ptr>>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) {
                unsafe { __return.write((*lhs.as_const_ptr()).wrapping_offset(-*rhs.as_const_ptr())) }
            }
        }

        impl<T> SubtractionUnsafe for $ptr {
            type SubtractionResult = isize;

            #[inline]
            unsafe fn subtraction(
                __return: *mut isize,
                lhs: LvalueRefUnsafe<Const<$ptr>>,
                rhs: LvalueRefUnsafe<Const<$ptr>>,
            ) {
                unsafe { __return.write((*lhs.as_const_ptr()).offset_from(*rhs.as_const_ptr())) }
            }
        }

        impl<T> AdditionAssignmentUnsafe<isize> for $ptr {
            type AdditionAssignmentResult = LvalueRefUnsafe<$ptr>;

            #[inline]
            unsafe fn addition_assignment(
                __return: *mut LvalueRefUnsafe<$ptr>,
                lhs: LvalueRefUnsafe<$ptr>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) {
                unsafe {
                    *lhs.as_ptr() = (*lhs.as_ptr()).wrapping_offset(*rhs.as_const_ptr());
                    __return.write(lhs);
                }
            }
        }

        impl<T> SubtractionAssignmentUnsafe<isize> for $ptr {
            type SubtractionAssignmentResult = LvalueRefUnsafe<$ptr>;

            #[inline]
            unsafe fn subtraction_assignment(
                __return: *mut LvalueRefUnsafe<$ptr>,
                lhs: LvalueRefUnsafe<$ptr>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) {
                unsafe {
                    *lhs.as_ptr() = (*lhs.as_ptr()).wrapping_offset(-*rhs.as_const_ptr());
                    __return.write(lhs);
                }
            }
        }
    )*};
}

raw_pointer_operators!(*mut T => T, *const T => Const<T>);

impl<T: ByteRepr> LogicalNot for Ptr<T> {
    type LogicalNotResult = bool;

    #[inline]
    fn logical_not(__return: Ptr<bool>, this: LvalueRef<Const<Ptr<T>>>) {
        __return.write(this.as_pointer().with(Ptr::is_null));
    }
}

impl<T> LogicalNotUnsafe for *mut T {
    type LogicalNotResult = bool;

    #[inline]
    unsafe fn logical_not(__return: *mut bool, this: LvalueRefUnsafe<Const<*mut T>>) {
        unsafe { __return.write((*this.as_const_ptr()).is_null()) }
    }
}

impl<T> LogicalNotUnsafe for *const T {
    type LogicalNotResult = bool;

    #[inline]
    unsafe fn logical_not(__return: *mut bool, this: LvalueRefUnsafe<Const<*const T>>) {
        unsafe { __return.write((*this.as_const_ptr()).is_null()) }
    }
}
