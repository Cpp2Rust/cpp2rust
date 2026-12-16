// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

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
    (@trait direct $name:ident, $name_unsafe:ident, $method:ident, $result:ident, $this:ident) => {
        pub trait $name<L: RemoveCvref<Type = Self> = operand!($this Self)>: ByteRepr + Sized {
            type $result;

            fn $method(this: L) -> Self::$result;
        }

        pub trait $name_unsafe<L: RemoveCvref<Type = Self> = operand_unsafe!($this Self)>:
            ByteRepr + Sized {
            type $result;

            unsafe fn $method(this: L) -> Self::$result;
        }
    };
    (@trait slot $name:ident, $name_unsafe:ident, $method:ident, $result:ident, $this:ident) => {
        pub trait $name<L: RemoveCvref<Type = Self> = operand!($this Self)>: ByteRepr + Sized {
            type $result: ByteRepr;

            fn $method(__return: Ptr<Self::$result>, this: L);
        }

        pub trait $name_unsafe<L: RemoveCvref<Type = Self> = operand_unsafe!($this Self)>:
            ByteRepr + Sized {
            type $result;

            unsafe fn $method(__return: *mut Self::$result, this: L);
        }
    };
}

unary_operator!(
    Indirection, IndirectionUnsafe, indirection, IndirectionResult, const, direct;
    ClassMemberAccess, ClassMemberAccessUnsafe, class_member_access, ClassMemberAccessResult, const,
        direct;
    AddressOf, AddressOfUnsafe, address_of, AddressOfResult, const, direct;
    UnaryPlus, UnaryPlusUnsafe, unary_plus, UnaryPlusResult, const, slot;
    UnaryMinus, UnaryMinusUnsafe, unary_minus, UnaryMinusResult, const, slot;
    BitwiseNot, BitwiseNotUnsafe, bitwise_not, BitwiseNotResult, const, slot;
    LogicalNot, LogicalNotUnsafe, logical_not, LogicalNotResult, const, direct;
    PrefixIncrement, PrefixIncrementUnsafe, prefix_increment, PrefixIncrementResult, mut, direct;
    PostfixIncrement, PostfixIncrementUnsafe, postfix_increment, PostfixIncrementResult, mut, slot;
    PrefixDecrement, PrefixDecrementUnsafe, prefix_decrement, PrefixDecrementResult, mut, direct;
    PostfixDecrement, PostfixDecrementUnsafe, postfix_decrement, PostfixDecrementResult, mut, slot;
);

// The type of *it, which the converter resolves as C++ does in the bounds of
// rules.
pub type IndirectionResult<I> = <I as Indirection>::IndirectionResult;

pub type IndirectionResultUnsafe<I> = <I as IndirectionUnsafe>::IndirectionResult;

macro_rules! binary_operator {
    ($($name:ident, $name_unsafe:ident, $method:ident, $result:ident, $lhs:ident, $kind:ident;)*) => {$(
        binary_operator!(@trait $kind $name, $name_unsafe, $method, $result, $lhs);
    )*};
    (@trait direct $name:ident, $name_unsafe:ident, $method:ident, $result:ident, $lhs:ident) => {
        pub trait $name<
            U: ByteRepr = Self,
            L: RemoveCvref<Type = Self> = operand!($lhs Self),
            R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
        >: ByteRepr + Sized
        {
            type $result;

            fn $method(lhs: L, rhs: R) -> Self::$result;
        }

        pub trait $name_unsafe<
            U: ByteRepr = Self,
            L: RemoveCvref<Type = Self> = operand_unsafe!($lhs Self),
            R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
        >: ByteRepr + Sized
        {
            type $result;

            unsafe fn $method(lhs: L, rhs: R) -> Self::$result;
        }
    };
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
            U: ByteRepr = Self,
            L: RemoveCvref<Type = Self> = operand_unsafe!($lhs Self),
            R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
        >: ByteRepr + Sized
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
    LogicalAnd, LogicalAndUnsafe, logical_and, LogicalAndResult, const, direct;
    LogicalOr, LogicalOrUnsafe, logical_or, LogicalOrResult, const, direct;
    Comma, CommaUnsafe, comma, CommaResult, const, direct;
    PointerToMember, PointerToMemberUnsafe, pointer_to_member, PointerToMemberResult, const,
        direct;
    Subscripting, SubscriptingUnsafe, subscripting, SubscriptingResult, const, direct;
    MultiplicationAssignment, MultiplicationAssignmentUnsafe, multiplication_assignment,
        MultiplicationAssignmentResult, mut, direct;
    DivisionAssignment, DivisionAssignmentUnsafe, division_assignment,
        DivisionAssignmentResult, mut, direct;
    RemainderAssignment, RemainderAssignmentUnsafe, remainder_assignment,
        RemainderAssignmentResult, mut, direct;
    AdditionAssignment, AdditionAssignmentUnsafe, addition_assignment,
        AdditionAssignmentResult, mut, direct;
    SubtractionAssignment, SubtractionAssignmentUnsafe, subtraction_assignment,
        SubtractionAssignmentResult, mut, direct;
    LeftShiftAssignment, LeftShiftAssignmentUnsafe, left_shift_assignment,
        LeftShiftAssignmentResult, mut, direct;
    RightShiftAssignment, RightShiftAssignmentUnsafe, right_shift_assignment,
        RightShiftAssignmentResult, mut, direct;
    BitwiseAndAssignment, BitwiseAndAssignmentUnsafe, bitwise_and_assignment,
        BitwiseAndAssignmentResult, mut, direct;
    BitwiseXorAssignment, BitwiseXorAssignmentUnsafe, bitwise_xor_assignment,
        BitwiseXorAssignmentResult, mut, direct;
    BitwiseOrAssignment, BitwiseOrAssignmentUnsafe, bitwise_or_assignment,
        BitwiseOrAssignmentResult, mut, direct;
);

macro_rules! increment_decrement {
    ($v:ident => $inc:expr, $dec:expr; $(<$($param:ident $(: $bound:path)?),*> $ty:ty),*) => {$(
        impl<$($param: ByteRepr),*> PrefixIncrement for $ty {
            type PrefixIncrementResult = LvalueRef<$ty>;

            #[inline]
            fn prefix_increment(this: LvalueRef<$ty>) -> LvalueRef<$ty> {
                this.as_pointer().with_mut(|$v: &mut $ty| *$v = $inc);
                this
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
            fn prefix_decrement(this: LvalueRef<$ty>) -> LvalueRef<$ty> {
                this.as_pointer().with_mut(|$v: &mut $ty| *$v = $dec);
                this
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
    ($v:ident => $inc:expr, $dec:expr; $(<$($param:ident $(: $bound:path)?),*> $ty:ty),*) => {$(
        impl<$($param $(: $bound)?),*> PrefixIncrementUnsafe for $ty
        where
            $ty: ByteRepr,
        {
            type PrefixIncrementResult = LvalueRefUnsafe<$ty>;

            #[inline]
            unsafe fn prefix_increment(this: LvalueRefUnsafe<$ty>) -> LvalueRefUnsafe<$ty> {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                *$v = $inc;
                this
            }
        }

        impl<$($param $(: $bound)?),*> PostfixIncrementUnsafe for $ty
        where
            $ty: ByteRepr,
        {
            type PostfixIncrementResult = $ty;

            #[inline]
            unsafe fn postfix_increment(__return: *mut $ty, this: LvalueRefUnsafe<$ty>) {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                let new = $inc;
                unsafe { __return.write(std::mem::replace($v, new)) };
            }
        }

        impl<$($param $(: $bound)?),*> PrefixDecrementUnsafe for $ty
        where
            $ty: ByteRepr,
        {
            type PrefixDecrementResult = LvalueRefUnsafe<$ty>;

            #[inline]
            unsafe fn prefix_decrement(this: LvalueRefUnsafe<$ty>) -> LvalueRefUnsafe<$ty> {
                let $v: &mut $ty = unsafe { &mut *this.as_ptr() };
                *$v = $dec;
                this
            }
        }

        impl<$($param $(: $bound)?),*> PostfixDecrementUnsafe for $ty
        where
            $ty: ByteRepr,
        {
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

increment_decrement!(
    v => v.offset(1), v.offset(-1);
    <T: ByteRepr> Ptr<T>, <T: ByteRepr> Ptr<Const<T>>
);

increment_decrement_unsafe!(
    v => v.wrapping_offset(1), v.wrapping_offset(-1);
    <T> *mut T, <T> *const T
);

impl<T: ByteRepr> Indirection for Ptr<T> {
    type IndirectionResult = LvalueRef<T>;

    #[inline]
    fn indirection(this: LvalueRef<Const<Ptr<T>>>) -> LvalueRef<T> {
        LvalueRef::bind(this.as_pointer().with(Ptr::clone))
    }
}

impl<T: ByteRepr> Indirection for Ptr<Const<T>> {
    type IndirectionResult = LvalueRef<Const<T>>;

    #[inline]
    fn indirection(this: LvalueRef<Const<Ptr<Const<T>>>>) -> LvalueRef<Const<T>> {
        LvalueRef::bind(this.as_pointer().with(|p| p.cast_mut()))
    }
}

impl<T: ByteRepr> Subscripting<isize> for Ptr<Const<T>> {
    type SubscriptingResult = LvalueRef<Const<T>>;

    #[inline]
    fn subscripting(
        lhs: LvalueRef<Const<Ptr<Const<T>>>>,
        rhs: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Const<T>> {
        LvalueRef::bind(
            lhs.as_pointer()
                .with(|p| p.offset(rhs.as_pointer().read()).cast_mut()),
        )
    }
}

impl<T: ByteRepr> Subscripting<isize> for Ptr<T> {
    type SubscriptingResult = LvalueRef<T>;

    #[inline]
    fn subscripting(lhs: LvalueRef<Const<Ptr<T>>>, rhs: LvalueRef<Const<isize>>) -> LvalueRef<T> {
        LvalueRef::bind(lhs.as_pointer().with(|p| p.offset(rhs.as_pointer().read())))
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
        let lhs = lhs.as_pointer().with(Ptr::<T>::get_offset);
        let rhs = rhs.as_pointer().with(Ptr::<T>::get_offset);
        __return.write(lhs as isize - rhs as isize);
    }
}

impl<T: ByteRepr> Addition<isize> for Ptr<Const<T>> {
    type AdditionResult = Ptr<Const<T>>;

    #[inline]
    fn addition(
        __return: Ptr<Ptr<Const<T>>>,
        lhs: LvalueRef<Const<Ptr<Const<T>>>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        __return.write(lhs.as_pointer().with(|p| p.offset(rhs.as_pointer().read())));
    }
}

impl<T: ByteRepr> Addition<Ptr<Const<T>>> for isize {
    type AdditionResult = Ptr<Const<T>>;

    #[inline]
    fn addition(
        __return: Ptr<Ptr<Const<T>>>,
        lhs: LvalueRef<Const<isize>>,
        rhs: LvalueRef<Const<Ptr<Const<T>>>>,
    ) {
        __return.write(rhs.as_pointer().with(|p| p.offset(lhs.as_pointer().read())));
    }
}

impl<T: ByteRepr> Subtraction<isize> for Ptr<Const<T>> {
    type SubtractionResult = Ptr<Const<T>>;

    #[inline]
    fn subtraction(
        __return: Ptr<Ptr<Const<T>>>,
        lhs: LvalueRef<Const<Ptr<Const<T>>>>,
        rhs: LvalueRef<Const<isize>>,
    ) {
        __return.write(
            lhs.as_pointer()
                .with(|p| p.offset(-rhs.as_pointer().read())),
        );
    }
}

impl<T: ByteRepr> Subtraction for Ptr<Const<T>> {
    type SubtractionResult = isize;

    #[inline]
    fn subtraction(
        __return: Ptr<isize>,
        lhs: LvalueRef<Const<Ptr<Const<T>>>>,
        rhs: LvalueRef<Const<Ptr<Const<T>>>>,
    ) {
        let lhs = lhs.as_pointer().with(Ptr::<Const<T>>::get_offset);
        let rhs = rhs.as_pointer().with(Ptr::<Const<T>>::get_offset);
        __return.write(lhs as isize - rhs as isize);
    }
}

impl<T: ByteRepr> AdditionAssignment<isize> for Ptr<T> {
    type AdditionAssignmentResult = LvalueRef<Ptr<T>>;

    #[inline]
    fn addition_assignment(
        lhs: LvalueRef<Ptr<T>>,
        rhs: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Ptr<T>> {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|p| *p = p.offset(n));
        lhs
    }
}

impl<T: ByteRepr> SubtractionAssignment<isize> for Ptr<T> {
    type SubtractionAssignmentResult = LvalueRef<Ptr<T>>;

    #[inline]
    fn subtraction_assignment(
        lhs: LvalueRef<Ptr<T>>,
        rhs: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Ptr<T>> {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|p| *p = p.offset(-n));
        lhs
    }
}

impl<T: ByteRepr> AdditionAssignment<isize> for Ptr<Const<T>> {
    type AdditionAssignmentResult = LvalueRef<Ptr<Const<T>>>;

    #[inline]
    fn addition_assignment(
        lhs: LvalueRef<Ptr<Const<T>>>,
        rhs: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Ptr<Const<T>>> {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|p| *p = p.offset(n));
        lhs
    }
}

impl<T: ByteRepr> SubtractionAssignment<isize> for Ptr<Const<T>> {
    type SubtractionAssignmentResult = LvalueRef<Ptr<Const<T>>>;

    #[inline]
    fn subtraction_assignment(
        lhs: LvalueRef<Ptr<Const<T>>>,
        rhs: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Ptr<Const<T>>> {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|p| *p = p.offset(-n));
        lhs
    }
}

macro_rules! raw_pointer_operators {
    ($($ptr:ty),*) => {$(
        impl<T: 'static> IndirectionUnsafe for $ptr {
            type IndirectionResult = LvalueRefUnsafe<T>;

            #[inline]
            unsafe fn indirection(this: LvalueRefUnsafe<Const<$ptr>>) -> LvalueRefUnsafe<T> {
                LvalueRefUnsafe::bind(unsafe { *this.as_const_ptr() })
            }
        }

        impl<T: 'static> SubscriptingUnsafe<isize> for $ptr {
            type SubscriptingResult = LvalueRefUnsafe<T>;

            #[inline]
            unsafe fn subscripting(
                lhs: LvalueRefUnsafe<Const<$ptr>>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) -> LvalueRefUnsafe<T> {
                LvalueRefUnsafe::bind(unsafe { (*lhs.as_const_ptr()).wrapping_offset(*rhs.as_const_ptr()) })
            }
        }

        impl<T: 'static> AdditionUnsafe<isize> for $ptr {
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

        impl<T: 'static> AdditionUnsafe<$ptr> for isize {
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

        impl<T: 'static> SubtractionUnsafe<isize> for $ptr {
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

        impl<T: 'static> SubtractionUnsafe for $ptr {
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

        impl<T: 'static> AdditionAssignmentUnsafe<isize> for $ptr {
            type AdditionAssignmentResult = LvalueRefUnsafe<$ptr>;

            #[inline]
            unsafe fn addition_assignment(
                lhs: LvalueRefUnsafe<$ptr>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) -> LvalueRefUnsafe<$ptr> {
                unsafe { *lhs.as_ptr() = (*lhs.as_ptr()).wrapping_offset(*rhs.as_const_ptr()) };
                lhs
            }
        }

        impl<T: 'static> SubtractionAssignmentUnsafe<isize> for $ptr {
            type SubtractionAssignmentResult = LvalueRefUnsafe<$ptr>;

            #[inline]
            unsafe fn subtraction_assignment(
                lhs: LvalueRefUnsafe<$ptr>,
                rhs: LvalueRefUnsafe<Const<isize>>,
            ) -> LvalueRefUnsafe<$ptr> {
                unsafe { *lhs.as_ptr() = (*lhs.as_ptr()).wrapping_offset(-*rhs.as_const_ptr()) };
                lhs
            }
        }
    )*};
}

raw_pointer_operators!(*mut T, *const T);

impl<T: ByteRepr> LogicalNot for Ptr<T> {
    type LogicalNotResult = bool;

    #[inline]
    fn logical_not(this: LvalueRef<Const<Ptr<T>>>) -> bool {
        this.as_pointer().with(Ptr::<T>::is_null)
    }
}

impl<T: ByteRepr> LogicalNot for Ptr<Const<T>> {
    type LogicalNotResult = bool;

    #[inline]
    fn logical_not(this: LvalueRef<Const<Ptr<Const<T>>>>) -> bool {
        this.as_pointer().with(Ptr::<Const<T>>::is_null)
    }
}

impl<T: 'static> LogicalNotUnsafe for *mut T {
    type LogicalNotResult = bool;

    #[inline]
    unsafe fn logical_not(this: LvalueRefUnsafe<Const<*mut T>>) -> bool {
        unsafe { (*this.as_const_ptr()).is_null() }
    }
}

impl<T: 'static> LogicalNotUnsafe for *const T {
    type LogicalNotResult = bool;

    #[inline]
    unsafe fn logical_not(this: LvalueRefUnsafe<Const<*const T>>) -> bool {
        unsafe { (*this.as_const_ptr()).is_null() }
    }
}
