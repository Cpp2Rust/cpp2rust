// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(private_bounds)]

use std::any::{Any, TypeId};
use std::cell::UnsafeCell;
use std::rc::Rc;

use crate::conversion::{
    ConvertibleTo, ConvertibleToUnsafe, copy_initialize, copy_initialize_unsafe,
};
use crate::fn_ptr_arg::{ArgList, ArgRepr, FnPtrArg, FnPtrArgs, record_from_repr};
use crate::initialization::ZeroInitialization;
use crate::invocable::{Invocable, InvocableUnsafe};
use crate::rc::Ptr;
use crate::reference::{LvalueRef, LvalueRefUnsafe};
use crate::reinterpret::ByteRepr;
use crate::void::{AnyPtr, ErasedPtr};

pub(crate) trait FnSig: Copy + 'static {
    type Args: FnPtrArgs;
    type Ret: FnPtrArg;
    fn fn_addr(&self) -> usize;
    fn call_direct(self, args: Self::Args) -> Self::Ret;
}

macro_rules! impl_fn_sig {
    () => {
        impl_fn_sig!(@gen A B C D E F G H I J K L M N O P Q S T U V W X Y);
    };
    (@gen $($a:ident)*) => {
        impl<R: FnPtrArg $(, $a: FnPtrArg)*> FnSig for fn($($a,)*) -> R {
            type Args = ($($a,)*);
            type Ret = R;
            #[inline]
            fn fn_addr(&self) -> usize { *self as *const () as usize }

            #[inline]
            #[allow(non_snake_case)]
            fn call_direct(self, args: Self::Args) -> R {
                let ($($a,)*) = args;
                self($($a,)*)
            }
        }
        impl_fn_sig!(@peel $($a)*);
    };
    (@peel) => {};
    (@peel $head:ident $($tail:ident)*) => {
        impl_fn_sig!(@gen $($tail)*);
    };
}
impl_fn_sig!();

// Build a trampoline adaptor for a function pointer of one type to be called
// through a different type.
trait Adapted: Any {
    fn call_adapted(&self, args: ArgList) -> ArgRepr;

    fn copy_from(&self) -> Option<Rc<dyn Adapted>> {
        None
    }

    fn move_from(&self) -> Option<Rc<dyn Adapted>> {
        None
    }

    fn destroy(&self) {}

    fn specializations(&self) -> &[Rc<dyn Any>] {
        panic!("ub: not a generic lambda");
    }
}

impl<T: FnSig> Adapted for T {
    fn call_adapted(&self, args: ArgList) -> ArgRepr {
        let converted_args = T::Args::from_list(args);
        self.call_direct(converted_args).to_repr()
    }
}

trait Lambda<T: FnSig> {
    fn call(&self, args: T::Args) -> T::Ret;
    fn copy_from(&self) -> Box<dyn Lambda<T>>;
    fn move_from(&self) -> Box<dyn Lambda<T>>;
    fn destroy(&self);
}

struct LambdaSafe<L, C> {
    captures: L,
    call: C,
    copy_from: fn(&L) -> L,
    move_from: fn(&L) -> L,
    destroy: fn(&L),
}

struct LambdaUnsafe<L, C> {
    captures: UnsafeCell<L>,
    call: C,
    copy_from: fn(&mut L) -> L,
    move_from: fn(&mut L) -> L,
    destroy: fn(&mut L),
}

struct Closure<T: FnSig>(Box<dyn Lambda<T>>);

impl<T: FnSig> Adapted for Closure<T> {
    fn call_adapted(&self, args: ArgList) -> ArgRepr {
        let converted_args = T::Args::from_list(args);
        self.0.call(converted_args).to_repr()
    }

    fn copy_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(Rc::new(Closure::<T>(self.0.copy_from())))
    }

    fn move_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(Rc::new(Closure::<T>(self.0.move_from())))
    }

    fn destroy(&self) {
        self.0.destroy();
    }
}

pub struct FnPtr<T: FnSig> {
    // Address of the function this pointer was created from. 0 for null,
    // which is never the address of a function.
    addr: usize,
    // The function as directly callable through T: the fast path, taken
    // whenever this pointer's type hasn't changed (or was cast back to a
    // type it already had), with no conversion overhead at all.
    current: Option<T>,
    // The function this pointer was created from, kept type-erased (but
    // still callable, through `Adapted`).
    original: Option<Rc<dyn Adapted>>,
}

impl<T: FnSig> FnPtr<T> {
    #[inline]
    pub fn null() -> Self {
        FnPtr {
            addr: 0,
            current: None,
            original: None,
        }
    }

    #[inline]
    pub(crate) fn address(&self) -> usize {
        self.addr
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.addr == 0
    }

    #[inline]
    pub fn new(f: T) -> Self {
        FnPtr {
            addr: f.fn_addr(),
            current: Some(f),
            original: None,
        }
    }

    // Calls this pointer's function with `args`, dispatching to whichever of
    // `current`/`original` is set. Used by the per-arity `call` methods
    // below, which are what generated code actually calls.
    fn call_args(&self, args: T::Args) -> T::Ret {
        if self.is_null() {
            panic!("ub: null fn pointer call");
        }
        if let Some(f) = self.current {
            return f.call_direct(args);
        }
        if let Some(original) = &self.original {
            let closure: &dyn Any = &**original;
            if let Some(closure) = closure.downcast_ref::<Closure<T>>() {
                return closure.0.call(args);
            }
            return T::Ret::from_repr(original.call_adapted(args.to_list()));
        }
        panic!("ub: calling through incompatible fn pointer type");
    }

    // Builds a `FnPtr<U>` for the same function, automatically synthesizing
    // a call-through adaptor when U isn't this pointer's current or original
    // type. Casting the result back to a type it already had recovers that
    // exact function, calling it directly rather than through an adaptor.
    pub fn cast<U: FnSig>(&self) -> FnPtr<U> {
        if self.is_null() {
            return FnPtr::null();
        }

        // The current function, if it already has type U.
        let current_as_u = self.current.as_ref().and_then(|current| {
            let current: &dyn Any = current;
            current.downcast_ref::<U>().copied()
        });
        // The function this pointer was created from, if it has type U.
        // While `original` is unset, that is the current function.
        let original_as_u = match &self.original {
            Some(original) => {
                let original: &dyn Any = &**original;
                original.downcast_ref::<U>().copied()
            }
            None => current_as_u,
        };

        // Casting to the same type keeps the pointer as is.
        let original = if TypeId::of::<T>() == TypeId::of::<U>() {
            self.original.clone()
        } else {
            self.boxed_original()
        };

        FnPtr {
            addr: self.addr,
            current: current_as_u.or(original_as_u),
            original,
        }
    }

    pub fn copy_from(&self) -> Self {
        FnPtr {
            addr: self.addr,
            current: self.current,
            original: self
                .original
                .as_ref()
                .map(|original| original.copy_from().unwrap_or_else(|| original.clone())),
        }
    }

    pub fn move_from(&self) -> Self {
        FnPtr {
            addr: self.addr,
            current: self.current,
            original: self
                .original
                .as_ref()
                .map(|original| original.move_from().unwrap_or_else(|| original.clone())),
        }
    }

    pub fn destroy(&self) {
        if let Some(original) = &self.original {
            original.destroy();
        }
    }

    fn boxed_original(&self) -> Option<Rc<dyn Adapted>> {
        match &self.original {
            Some(original) => Some(original.clone()),
            None => self
                .current
                .map(|current| Rc::new(current) as Rc<dyn Adapted>),
        }
    }
}

// Per-arity, positional `call` methods -- what generated code actually
// invokes, e.g. `fn_ptr.call(a0, a1)`.
macro_rules! impl_fn_ptr_call {
    () => {
        impl_fn_ptr_call!(@gen A B C D E F G H I J K L M N O P Q S T U V W X Y);
    };
    (@gen $($a:ident)*) => {
        impl<R: FnPtrArg $(, $a: FnPtrArg)*> FnPtr<fn($($a,)*) -> R> {
            #[inline]
            #[allow(non_snake_case, clippy::too_many_arguments)]
            pub fn call(&self $(, $a: $a)*) -> R {
                self.call_args(($($a,)*))
            }

            pub fn from_lambda<Captures: 'static>(
                captures: Captures,
                call: fn(&Captures $(, $a)*) -> R,
                copy_from: fn(&Captures) -> Captures,
                move_from: fn(&Captures) -> Captures,
                destroy: fn(&Captures),
            ) -> Self {
                let lambda = LambdaSafe { captures, call, copy_from, move_from, destroy };
                FnPtr {
                    addr: call as usize,
                    current: None,
                    original: Some(Rc::new(Closure::<fn($($a,)*) -> R>(Box::new(lambda)))),
                }
            }

            pub fn from_lambda_unsafe<Captures: 'static>(
                captures: Captures,
                call: fn(&mut Captures $(, $a)*) -> R,
                copy_from: fn(&mut Captures) -> Captures,
                move_from: fn(&mut Captures) -> Captures,
                destroy: fn(&mut Captures),
            ) -> Self {
                let lambda = LambdaUnsafe {
                    captures: UnsafeCell::new(captures),
                    call,
                    copy_from,
                    move_from,
                    destroy,
                };
                FnPtr {
                    addr: call as usize,
                    current: None,
                    original: Some(Rc::new(Closure::<fn($($a,)*) -> R>(Box::new(lambda)))),
                }
            }
        }

        impl<Captures: 'static, R: FnPtrArg $(, $a: FnPtrArg)*> Lambda<fn($($a,)*) -> R>
            for LambdaSafe<Captures, fn(&Captures $(, $a)*) -> R>
        {
            #[allow(non_snake_case)]
            fn call(&self, ($($a,)*): ($($a,)*)) -> R {
                (self.call)(&self.captures $(, $a)*)
            }

            fn copy_from(&self) -> Box<dyn Lambda<fn($($a,)*) -> R>> {
                Box::new(LambdaSafe {
                    captures: (self.copy_from)(&self.captures),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn move_from(&self) -> Box<dyn Lambda<fn($($a,)*) -> R>> {
                Box::new(LambdaSafe {
                    captures: (self.move_from)(&self.captures),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn destroy(&self) {
                (self.destroy)(&self.captures)
            }
        }

        impl<Captures: 'static, R: FnPtrArg $(, $a: FnPtrArg)*> Lambda<fn($($a,)*) -> R>
            for LambdaUnsafe<Captures, fn(&mut Captures $(, $a)*) -> R>
        {
            #[allow(non_snake_case)]
            fn call(&self, ($($a,)*): ($($a,)*)) -> R {
                (self.call)(unsafe { &mut *self.captures.get() } $(, $a)*)
            }

            fn copy_from(&self) -> Box<dyn Lambda<fn($($a,)*) -> R>> {
                Box::new(LambdaUnsafe {
                    captures: UnsafeCell::new((self.copy_from)(unsafe {
                        &mut *self.captures.get()
                    })),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn move_from(&self) -> Box<dyn Lambda<fn($($a,)*) -> R>> {
                Box::new(LambdaUnsafe {
                    captures: UnsafeCell::new((self.move_from)(unsafe {
                        &mut *self.captures.get()
                    })),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn destroy(&self) {
                (self.destroy)(unsafe { &mut *self.captures.get() })
            }
        }
        impl_fn_ptr_call!(@peel $($a)*);
    };
    (@peel) => {};
    (@peel $head:ident $($tail:ident)*) => {
        impl_fn_ptr_call!(@gen $($tail)*);
    };
}
impl_fn_ptr_call!();

// [func.require]: INVOKE of a function pointer calls the function with its
// parameters copy-initialized from the arguments.
macro_rules! impl_fn_ptr_invocable {
    () => {
        impl_fn_ptr_invocable!(@gen
            (A0 P0 a0) (A1 P1 a1) (A2 P2 a2) (A3 P3 a3) (A4 P4 a4) (A5 P5 a5)
            (A6 P6 a6) (A7 P7 a7) (A8 P8 a8) (A9 P9 a9) (A10 P10 a10) (A11 P11 a11)
            (A12 P12 a12) (A13 P13 a13) (A14 P14 a14) (A15 P15 a15) (A16 P16 a16) (A17 P17 a17)
            (A18 P18 a18) (A19 P19 a19) (A20 P20 a20) (A21 P21 a21) (A22 P22 a22) (A23 P23 a23)
        );
    };
    (@gen $(($A:ident $P:ident $a:ident))*) => {
        impl<$($A, $P,)* R> Invocable<($($A,)*)> for FnPtr<fn($($P),*) -> R>
        where
            R: FnPtrArg,
            $($P: FnPtrArg + ByteRepr + ZeroInitialization, $A: ConvertibleTo<$P>,)*
        {
            type InvocableResult = R;

            fn invoke(this: LvalueRef<Self>, ($($a,)*): ($($A,)*)) -> R {
                let function = this.as_pointer().with(FnPtr::clone);
                function.call($(copy_initialize::<$A, $P>($a)),*)
            }
        }

        impl<$($A, $P,)* R> InvocableUnsafe<($($A,)*)> for FnPtr<fn($($P),*) -> R>
        where
            R: FnPtrArg,
            $($P: FnPtrArg, $A: ConvertibleToUnsafe<$P>,)*
        {
            type InvocableResult = R;

            unsafe fn invoke(this: LvalueRefUnsafe<Self>, ($($a,)*): ($($A,)*)) -> R {
                unsafe {
                    let function = (*this.as_ptr()).clone();
                    function.call($(copy_initialize_unsafe::<$A, $P>($a)),*)
                }
            }
        }

        impl<$($A, $P,)* R> InvocableUnsafe<($($A,)*)> for Option<unsafe fn($($P),*) -> R>
        where
            $($A: ConvertibleToUnsafe<$P>,)*
        {
            type InvocableResult = R;

            unsafe fn invoke(this: LvalueRefUnsafe<Self>, ($($a,)*): ($($A,)*)) -> R {
                unsafe {
                    let function = (*this.as_ptr()).expect("ub: null fn pointer call");
                    function($(copy_initialize_unsafe::<$A, $P>($a)),*)
                }
            }
        }

        impl_fn_ptr_invocable!(@peel $(($A $P $a))*);
    };
    (@peel) => {};
    (@peel $head:tt $($tail:tt)*) => {
        impl_fn_ptr_invocable!(@gen $($tail)*);
    };
}
impl_fn_ptr_invocable!();

#[derive(Clone, Copy)]
pub struct Generic;

impl FnSig for Generic {
    type Args = ();
    type Ret = ();
    fn fn_addr(&self) -> usize {
        panic!("ub: a generic lambda has no single function address");
    }
    fn call_direct(self, _args: ()) {
        panic!("ub: calling a generic lambda without a signature");
    }
}

struct GenericLambda<Captures> {
    captures: Captures,
    specializations: Vec<Rc<dyn Any>>,
    make_specializations: fn(&Captures) -> Vec<Rc<dyn Any>>,
    copy_from: fn(&Captures) -> Captures,
    move_from: fn(&Captures) -> Captures,
    destroy: fn(&Captures),
}

impl<Captures: 'static> GenericLambda<Captures> {
    fn with_captures(&self, captures: Captures) -> Rc<dyn Adapted> {
        Rc::new(GenericLambda {
            specializations: (self.make_specializations)(&captures),
            captures,
            make_specializations: self.make_specializations,
            copy_from: self.copy_from,
            move_from: self.move_from,
            destroy: self.destroy,
        })
    }
}

impl<Captures: 'static> Adapted for GenericLambda<Captures> {
    fn call_adapted(&self, _args: ArgList) -> ArgRepr {
        panic!("ub: calling a generic lambda without a signature");
    }

    fn copy_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(self.with_captures((self.copy_from)(&self.captures)))
    }

    fn move_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(self.with_captures((self.move_from)(&self.captures)))
    }

    fn destroy(&self) {
        (self.destroy)(&self.captures)
    }

    fn specializations(&self) -> &[Rc<dyn Any>] {
        &self.specializations
    }
}

impl FnPtr<Generic> {
    pub fn from_generic_lambda<Captures: 'static>(
        captures: Captures,
        make_specializations: fn(&Captures) -> Vec<Rc<dyn Any>>,
        copy_from: fn(&Captures) -> Captures,
        move_from: fn(&Captures) -> Captures,
        destroy: fn(&Captures),
    ) -> Self {
        let lambda: Rc<dyn Adapted> = Rc::new(GenericLambda {
            specializations: make_specializations(&captures),
            captures,
            make_specializations,
            copy_from,
            move_from,
            destroy,
        });
        FnPtr {
            addr: Rc::as_ptr(&lambda) as *const () as usize,
            current: None,
            original: Some(lambda),
        }
    }

    pub fn spec<U: FnSig>(&self, index: usize) -> FnPtr<U> {
        assert!(!self.is_null(), "ub: null fn pointer call");
        self.original.as_ref().unwrap().specializations()[index]
            .downcast_ref::<FnPtr<U>>()
            .expect("ub: calling through incompatible fn pointer type")
            .clone()
    }
}

impl<T: FnSig> Clone for FnPtr<T> {
    fn clone(&self) -> Self {
        FnPtr {
            addr: self.addr,
            current: self.current,
            original: self.original.clone(),
        }
    }
}

impl<T: FnSig> Default for FnPtr<T> {
    fn default() -> Self {
        Self::null()
    }
}

impl<T: FnSig> PartialEq for FnPtr<T> {
    fn eq(&self, other: &Self) -> bool {
        self.addr == other.addr
    }
}

impl<T: FnSig> Eq for FnPtr<T> {}

crate::operators!(
    <T: FnSig> FnPtr<T>,
    is_less = |a, b| a.with(|a| b.with(|b| a.address() < b.address())),
    is_greater = |a, b| a.with(|a| b.with(|b| a.address() > b.address())),
    is_less_equal = |a, b| a.with(|a| b.with(|b| a.address() <= b.address())),
    is_greater_equal = |a, b| a.with(|a| b.with(|b| a.address() >= b.address())),
    three_way = |a, b| -> crate::StrongOrdering {
        a.with(|a| b.with(|b| crate::StrongOrdering::from(a.address().cmp(&b.address()))))
    },
    logical_not = |a| -> bool { a.with(FnPtr::is_null) },
);

crate::operators_unsafe!(
    <T: FnSig> FnPtr<T>,
    is_less = |a, b| unsafe { (*a).address() < (*b).address() },
    is_greater = |a, b| unsafe { (*a).address() > (*b).address() },
    is_less_equal = |a, b| unsafe { (*a).address() <= (*b).address() },
    is_greater_equal = |a, b| unsafe { (*a).address() >= (*b).address() },
    three_way = |a, b| -> crate::StrongOrdering {
        unsafe { crate::StrongOrdering::from((*a).address().cmp(&(*b).address())) }
    },
    logical_not = |a| -> bool { unsafe { (*a).is_null() } },
);

impl<T: FnSig> crate::Cpp17EqualityComparable for FnPtr<T> {
    type EqualResult = bool;

    fn equal(
        __return: crate::Ptr<bool>,
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) {
        __return.write(<Self as crate::Cpp17EqualityComparable>::is_equal(a, b));
    }

    fn is_equal(
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) -> bool {
        a.as_pointer()
            .with(|a| b.as_pointer().with(|b| a.addr == b.addr))
    }
}

impl<T: FnSig> crate::NotEqualComparable for FnPtr<T> {
    type NotEqualResult = bool;

    fn not_equal(
        __return: crate::Ptr<bool>,
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) {
        __return.write(<Self as crate::NotEqualComparable>::is_not_equal(a, b));
    }

    fn is_not_equal(
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) -> bool {
        a.as_pointer()
            .with(|a| b.as_pointer().with(|b| a.addr != b.addr))
    }
}

impl<T: FnSig> crate::Cpp17EqualityComparableUnsafe for FnPtr<T> {
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) {
        unsafe {
            __return.write(<Self as crate::Cpp17EqualityComparableUnsafe>::is_equal(
                a, b,
            ))
        }
    }

    unsafe fn is_equal(
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> bool {
        unsafe { (*a.as_const_ptr()).addr == (*b.as_const_ptr()).addr }
    }
}

impl<T: FnSig> crate::NotEqualComparableUnsafe for FnPtr<T> {
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) {
        unsafe {
            __return.write(<Self as crate::NotEqualComparableUnsafe>::is_not_equal(
                a, b,
            ))
        }
    }

    unsafe fn is_not_equal(
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> bool {
        unsafe { (*a.as_const_ptr()).addr != (*b.as_const_ptr()).addr }
    }
}

impl<T: FnSig> ByteRepr for FnPtr<T> {}

impl<T: FnSig> crate::ZeroInitialization for FnPtr<T> {
    #[inline]
    fn zero_init() -> Self {
        FnPtr::null()
    }
}

impl<T: FnSig> crate::ZeroInitializationUnsafe for FnPtr<T> {
    #[inline]
    unsafe fn zero_init() -> Self {
        FnPtr::null()
    }
}

impl<T: FnSig> FnPtrArg for FnPtr<T> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T: FnSig> ErasedPtr for FnPtr<T> {
    fn as_bytes(&self) -> Ptr<u8> {
        panic!("byte view not supported on fn pointer");
    }
    fn byte_address(&self) -> usize {
        panic!("byte view not supported on fn pointer");
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn ErasedPtr) -> bool {
        other.as_any().downcast_ref::<FnPtr<T>>() == Some(self)
    }
    fn is_null(&self) -> bool {
        FnPtr::is_null(self)
    }
    fn to_int(&self) -> usize {
        panic!("function pointer to integer cast is not supported");
    }
    fn address_only(&self) -> Option<usize> {
        None
    }
}

impl<T: FnSig> FnPtr<T> {
    pub fn to_any(&self) -> AnyPtr {
        AnyPtr {
            ptr: Rc::new(self.clone()),
        }
    }
}

impl AnyPtr {
    pub fn cast_fn<T: FnSig>(&self) -> Option<FnPtr<T>> {
        self.ptr.as_any().downcast_ref::<FnPtr<T>>().cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_one(x: i32) -> i32 {
        x + 1
    }

    fn twice(x: i32) -> i32 {
        x * 2
    }

    #[test]
    fn call_null_and_equality() {
        let f = FnPtr::<fn(i32) -> i32>::new(add_one);
        assert!(!f.is_null());
        assert_eq!(f.call(1), 2);
        assert!(f == f.clone());
        assert!(f != FnPtr::new(twice as fn(i32) -> i32));
        assert!(FnPtr::<fn(i32) -> i32>::null().is_null());
        assert!(FnPtr::<fn(i32) -> i32>::null() == FnPtr::default());
        assert!(f != FnPtr::null());
    }

    #[test]
    #[should_panic(expected = "ub: null fn pointer call")]
    fn call_null_panics() {
        let f = FnPtr::<fn(i32) -> i32>::null();
        f.call(1);
    }

    #[test]
    fn cast_null_is_null() {
        let f = FnPtr::<fn(i32) -> i32>::null().cast::<fn(u32) -> u32>();
        assert!(f.is_null());
        assert!(f.cast::<fn(i32) -> i32>().is_null());
    }

    #[test]
    fn cast_to_same_type_keeps_pointer() {
        let f = FnPtr::<fn(i32) -> i32>::new(add_one);
        let same = f.cast::<fn(i32) -> i32>();
        assert_eq!(same.call(9), 10);
        assert!(same == f);
    }

    #[test]
    fn cast_same_size_primitive_and_back() {
        fn h(b: usize) -> u64 {
            b as u64
        }
        let f = FnPtr::<fn(usize) -> u64>::new(h);
        let g = f.cast::<fn(u64) -> u64>();
        assert_eq!(g.call(3), 3);
        // Equality is by the original function.
        assert!(g == f.cast::<fn(u64) -> u64>());
        let back = g.cast::<fn(usize) -> u64>();
        assert!(back == f);
        assert_eq!(back.call(3), 3);
    }

    #[test]
    fn cast_pointer_argument_via_reinterpret_cast() {
        fn add_offset(base: Ptr<i32>, offset: i32) -> i32 {
            base.read() + offset
        }
        let val: Ptr<i32> = Ptr::alloc(100);
        let f = FnPtr::<fn(Ptr<i32>, i32) -> i32>::new(add_offset);
        let g = f.cast::<fn(AnyPtr, i32) -> i32>();
        assert_eq!(g.call(val.to_any(), 42), 142);
    }

    #[test]
    #[should_panic(expected = "ub: calling through incompatible fn pointer type")]
    fn cast_incompatible_arity_compiles_but_panics_if_called() {
        let f = FnPtr::<fn(i32, i32) -> i32>::new(|a: i32, b: i32| a + b);
        let g = f.cast::<fn() -> i32>();
        g.call();
    }

    #[test]
    fn cast_chain_through_two_non_matching_types() {
        fn h(x: i32) -> i32 {
            x + 1
        }
        let a = FnPtr::<fn(i32) -> i32>::new(h);
        let b = a.cast::<fn()>();
        let c = b.cast::<fn(u32) -> u32>();
        assert_eq!(c.call(4), 5);
    }

    #[test]
    fn any_ptr_roundtrip() {
        let f = FnPtr::<fn(i32) -> i32>::new(twice);
        let any = f.to_any();
        assert!(!any.is_null());
        let back = any.cast_fn::<fn(i32) -> i32>().unwrap();
        assert_eq!(back.call(21), 42);
        assert!(back == f);
        assert!(any.cast_fn::<fn(u8)>().is_none());
    }

    #[test]
    #[should_panic(expected = "ub: calling through incompatible fn pointer type")]
    fn size_mismatch_does_not_silently_pass_smaller_arg() {
        fn f(x: u32) -> u32 {
            x
        }
        let g = FnPtr::<fn(u32) -> u32>::new(f).cast::<fn(u64) -> u64>();
        g.call(1);
    }
}
