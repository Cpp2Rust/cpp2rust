// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::convert::Infallible;
use std::marker::PhantomData;

use std::rc::Rc;

use crate::{
    Addition, AdditionAssignment, AdditionAssignmentUnsafe, AdditionUnsafe, ByteRepr, Const,
    EqualityComparable, EqualityComparableUnsafe, GreaterEqualComparable,
    GreaterEqualComparableUnsafe, GreaterThanComparable, GreaterThanComparableUnsafe, Indirection,
    IndirectionUnsafe, LessEqualComparable, LessEqualComparableUnsafe, LessThanComparable,
    LessThanComparableUnsafe, LvalueRef, LvalueRefUnsafe, MapNode, PostfixDecrement,
    PostfixDecrementUnsafe, PostfixIncrement, PostfixIncrementUnsafe, PrefixDecrement,
    PrefixDecrementUnsafe, PrefixIncrement, PrefixIncrementUnsafe, Ptr, Subscripting,
    SubscriptingUnsafe, Subtraction, SubtractionAssignment, SubtractionAssignmentUnsafe,
    SubtractionUnsafe, TotallyOrdered, TotallyOrderedUnsafe, UnsafeMapNode, Value,
};

pub trait CppIterator<T: ByteRepr>:
    Clone
    + ByteRepr
    + Indirection<IndirectionResult = LvalueRef<T>>
    + PrefixIncrement<PrefixIncrementResult = LvalueRef<Self>>
    + PostfixIncrement<PostfixIncrementResult = Self>
{
}

pub trait CppInputIterator<T: ByteRepr>: CppIterator<T> + EqualityComparable {}

pub trait CppBidirectionalIterator<T: ByteRepr>:
    CppInputIterator<T>
    + PrefixDecrement<PrefixDecrementResult = LvalueRef<Self>>
    + PostfixDecrement<PostfixDecrementResult = Self>
{
}

pub trait CppRandomAccessIterator<T: ByteRepr>:
    CppBidirectionalIterator<T>
    + TotallyOrdered
    + AdditionAssignment<isize, AdditionAssignmentResult = LvalueRef<Self>>
    + SubtractionAssignment<isize, SubtractionAssignmentResult = LvalueRef<Self>>
    + Addition<isize, AdditionResult = Self>
    + Subtraction<isize, SubtractionResult = Self>
    + Subtraction<Self, SubtractionResult = isize>
    + Subscripting<isize, SubscriptingResult = LvalueRef<T>>
{
}

pub trait UnsafeCppIterator<T>:
    Clone
    + IndirectionUnsafe<IndirectionResult = LvalueRefUnsafe<T>>
    + PrefixIncrementUnsafe<PrefixIncrementResult = LvalueRefUnsafe<Self>>
    + PostfixIncrementUnsafe<PostfixIncrementResult = Self>
{
}

pub trait UnsafeCppInputIterator<T>: UnsafeCppIterator<T> + EqualityComparableUnsafe {}

pub trait UnsafeCppBidirectionalIterator<T>:
    UnsafeCppInputIterator<T>
    + PrefixDecrementUnsafe<PrefixDecrementResult = LvalueRefUnsafe<Self>>
    + PostfixDecrementUnsafe<PostfixDecrementResult = Self>
{
}

pub trait UnsafeCppRandomAccessIterator<T>:
    UnsafeCppBidirectionalIterator<T>
    + TotallyOrderedUnsafe
    + AdditionAssignmentUnsafe<isize, AdditionAssignmentResult = LvalueRefUnsafe<Self>>
    + SubtractionAssignmentUnsafe<isize, SubtractionAssignmentResult = LvalueRefUnsafe<Self>>
    + AdditionUnsafe<isize, AdditionResult = Self>
    + SubtractionUnsafe<isize, SubtractionResult = Self>
    + SubtractionUnsafe<Self, SubtractionResult = isize>
    + SubscriptingUnsafe<isize, SubscriptingResult = LvalueRefUnsafe<T>>
{
}

macro_rules! step_operators {
    (increment $($rest:tt)*) => {
        step_operators!(@impl PrefixIncrement prefix_increment PrefixIncrementResult
            PostfixIncrement postfix_increment PostfixIncrementResult $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators!(@impl PrefixDecrement prefix_decrement PrefixDecrementResult
            PostfixDecrement postfix_decrement PostfixDecrementResult $($rest)*);
    };
    (@impl $prefix:ident $prefix_fn:ident $prefix_result:ident
     $postfix:ident $postfix_fn:ident $postfix_result:ident $ty:ty, |$it:ident| $step:expr) => {
        impl<T: ByteRepr> $prefix for $ty {
            type $prefix_result = LvalueRef<Self>;

            fn $prefix_fn(this: LvalueRef<Self>) -> LvalueRef<Self> {
                this.as_pointer().with_mut(|$it: &mut Self| $step);
                this
            }
        }

        impl<T: ByteRepr> $postfix for $ty {
            type $postfix_result = Self;

            fn $postfix_fn(__return: Ptr<Self>, this: LvalueRef<Self>) {
                __return.write(this.as_pointer().with_mut(|$it: &mut Self| {
                    let old = $it.clone();
                    $step;
                    old
                }));
            }
        }
    };
}

macro_rules! step_operators_unsafe {
    (increment $($rest:tt)*) => {
        step_operators_unsafe!(@impl PrefixIncrementUnsafe prefix_increment PrefixIncrementResult
            PostfixIncrementUnsafe postfix_increment PostfixIncrementResult $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators_unsafe!(@impl PrefixDecrementUnsafe prefix_decrement PrefixDecrementResult
            PostfixDecrementUnsafe postfix_decrement PostfixDecrementResult $($rest)*);
    };
    (@impl $prefix:ident $prefix_fn:ident $prefix_result:ident
     $postfix:ident $postfix_fn:ident $postfix_result:ident $ty:ty, |$it:ident| $step:expr) => {
        impl<T> $prefix for $ty {
            type $prefix_result = LvalueRefUnsafe<Self>;

            unsafe fn $prefix_fn(this: LvalueRefUnsafe<Self>) -> LvalueRefUnsafe<Self> {
                let $it: &mut Self = unsafe { &mut *this.as_ptr() };
                $step;
                this
            }
        }

        impl<T> $postfix for $ty {
            type $postfix_result = Self;

            unsafe fn $postfix_fn(__return: *mut Self, this: LvalueRefUnsafe<Self>) {
                let $it: &mut Self = unsafe { &mut *this.as_ptr() };
                let old = $it.clone();
                $step;
                unsafe { __return.write(old) };
            }
        }
    };
}

macro_rules! bidirectional_operators {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        impl<T: ByteRepr> Indirection for $ty {
            type IndirectionResult = LvalueRef<T>;

            fn indirection(this: LvalueRef<Const<Self>>) -> LvalueRef<T> {
                LvalueRef::bind(this.as_pointer().with(|$it: &Self| $deref))
            }
        }

        step_operators!(increment $ty, |$it| $next);
        step_operators!(decrement $ty, |$it| $prev);

        impl<T: ByteRepr> CppIterator<T> for $ty {}
        impl<T: ByteRepr> CppInputIterator<T> for $ty {}
        impl<T: ByteRepr> CppBidirectionalIterator<T> for $ty {}
    };
}

macro_rules! bidirectional_operators_unsafe {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        impl<T> IndirectionUnsafe for $ty {
            type IndirectionResult = LvalueRefUnsafe<T>;

            unsafe fn indirection(this: LvalueRefUnsafe<Const<Self>>) -> LvalueRefUnsafe<T> {
                let $it: &Self = unsafe { &*this.as_const_ptr() };
                LvalueRefUnsafe::bind($deref)
            }
        }

        step_operators_unsafe!(increment $ty, |$it| $next);
        step_operators_unsafe!(decrement $ty, |$it| $prev);

        impl<T> UnsafeCppIterator<T> for $ty {}
        impl<T> UnsafeCppInputIterator<T> for $ty {}
        impl<T> UnsafeCppBidirectionalIterator<T> for $ty {}
    };
}

impl<T: ByteRepr> CppIterator<T> for Ptr<T> {}
impl<T: ByteRepr> CppInputIterator<T> for Ptr<T> {}
impl<T: ByteRepr> CppBidirectionalIterator<T> for Ptr<T> {}
impl<T: ByteRepr> CppRandomAccessIterator<T> for Ptr<T> {}

impl<T> UnsafeCppIterator<T> for *mut T {}
impl<T> UnsafeCppInputIterator<T> for *mut T {}
impl<T> UnsafeCppBidirectionalIterator<T> for *mut T {}
impl<T> UnsafeCppRandomAccessIterator<T> for *mut T {}

impl<T> UnsafeCppIterator<T> for *const T {}
impl<T> UnsafeCppInputIterator<T> for *const T {}
impl<T> UnsafeCppBidirectionalIterator<T> for *const T {}
impl<T> UnsafeCppRandomAccessIterator<T> for *const T {}

macro_rules! uninhabited_iterator {
    ($name:ident, $what:literal) => {
        pub enum $name<T> {
            #[doc(hidden)]
            None(Infallible, PhantomData<T>),
        }

        impl<T> $name<T> {
            pub fn uninitialized() -> Self {
                panic!(concat!("no container provides ", $what, " yet"))
            }

            fn never(&self) -> ! {
                match self {
                    Self::None(never, _) => match *never {},
                }
            }
        }

        impl<T> Clone for $name<T> {
            fn clone(&self) -> Self {
                self.never()
            }
        }

        impl<T: 'static> ByteRepr for $name<T> {}

        impl<T: 'static> crate::Cpp17EqualityComparable for $name<T> {
            type EqualResult = bool;
            fn equal(
                __return: Ptr<bool>,
                this: LvalueRef<Const<Self>>,
                rhs: LvalueRef<Const<Self>>,
            ) {
                __return.write(<Self as crate::Cpp17EqualityComparable>::is_equal(
                    this, rhs,
                ));
            }
            fn is_equal(this: LvalueRef<Const<Self>>, _: LvalueRef<Const<Self>>) -> bool {
                this.as_pointer().with(|it| it.never())
            }
        }

        impl<T: 'static> crate::NotEqualComparable for $name<T> {
            type NotEqualResult = bool;
            fn not_equal(
                __return: Ptr<bool>,
                this: LvalueRef<Const<Self>>,
                rhs: LvalueRef<Const<Self>>,
            ) {
                __return.write(<Self as crate::NotEqualComparable>::is_not_equal(this, rhs));
            }
            fn is_not_equal(this: LvalueRef<Const<Self>>, _: LvalueRef<Const<Self>>) -> bool {
                this.as_pointer().with(|it| it.never())
            }
        }

        impl<T> crate::Cpp17EqualityComparableUnsafe for $name<T> {
            type EqualResult = bool;
            unsafe fn equal(
                __return: *mut bool,
                this: LvalueRefUnsafe<Const<Self>>,
                rhs: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    __return.write(<Self as crate::Cpp17EqualityComparableUnsafe>::is_equal(
                        this, rhs,
                    ))
                }
            }
            unsafe fn is_equal(
                this: LvalueRefUnsafe<Const<Self>>,
                _: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe { (*this.as_const_ptr()).never() }
            }
        }

        impl<T> crate::NotEqualComparableUnsafe for $name<T> {
            type NotEqualResult = bool;
            unsafe fn not_equal(
                __return: *mut bool,
                this: LvalueRefUnsafe<Const<Self>>,
                rhs: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    __return.write(<Self as crate::NotEqualComparableUnsafe>::is_not_equal(
                        this, rhs,
                    ))
                }
            }
            unsafe fn is_not_equal(
                this: LvalueRefUnsafe<Const<Self>>,
                _: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe { (*this.as_const_ptr()).never() }
            }
        }

        impl<T: 'static> crate::Constructor<(crate::RvalueRef<Self>,)> for $name<T> {
            fn constructor(_: Ptr<Self>, (src,): (crate::RvalueRef<Self>,)) {
                src.as_pointer().with(|it| it.never())
            }
        }

        impl<T: 'static> crate::Constructor<(LvalueRef<Const<Self>>,)> for $name<T> {
            fn constructor(_: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
                src.as_pointer().with(|it| it.never())
            }
        }

        impl<T> crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<Self>,)> for $name<T> {
            unsafe fn constructor(_: *mut Self, (src,): (crate::RvalueRefUnsafe<Self>,)) {
                unsafe { (*src.as_ptr()).never() }
            }
        }

        impl<T> crate::ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for $name<T> {
            unsafe fn constructor(_: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
                unsafe { (*src.as_const_ptr()).never() }
            }
        }

        impl<T> crate::Destructible for $name<T> {
            fn destroy(_: Ptr<Self>) {}
        }

        impl<T> crate::DestructibleUnsafe for $name<T> {
            unsafe fn destroy(_: *mut Self) {}
        }
    };
}

macro_rules! uninhabited_iterator_operators {
    ($($name:ident),*) => {$(
        impl<T: ByteRepr> Indirection for $name<T> {
            type IndirectionResult = LvalueRef<T>;

            fn indirection(this: LvalueRef<Const<Self>>) -> LvalueRef<T> {
                this.as_pointer().with(|it| it.never())
            }
        }

        impl<T: ByteRepr> PrefixIncrement for $name<T> {
            type PrefixIncrementResult = LvalueRef<Self>;

            fn prefix_increment(this: LvalueRef<Self>) -> LvalueRef<Self> {
                this.as_pointer().with(|it| it.never())
            }
        }

        impl<T: ByteRepr> PostfixIncrement for $name<T> {
            type PostfixIncrementResult = Self;

            fn postfix_increment(_: Ptr<Self>, this: LvalueRef<Self>) {
                this.as_pointer().with(|it| it.never())
            }
        }

        impl<T: ByteRepr> CppIterator<T> for $name<T> {}
    )*};
}

macro_rules! uninhabited_iterator_operators_unsafe {
    ($($name:ident),*) => {$(
        impl<T> IndirectionUnsafe for $name<T> {
            type IndirectionResult = LvalueRefUnsafe<T>;

            unsafe fn indirection(this: LvalueRefUnsafe<Const<Self>>) -> LvalueRefUnsafe<T> {
                unsafe { (*this.as_const_ptr()).never() }
            }
        }

        impl<T> PrefixIncrementUnsafe for $name<T> {
            type PrefixIncrementResult = LvalueRefUnsafe<Self>;

            unsafe fn prefix_increment(this: LvalueRefUnsafe<Self>) -> LvalueRefUnsafe<Self> {
                unsafe { (*this.as_ptr()).never() }
            }
        }

        impl<T> PostfixIncrementUnsafe for $name<T> {
            type PostfixIncrementResult = Self;

            unsafe fn postfix_increment(_: *mut Self, this: LvalueRefUnsafe<Self>) {
                unsafe { (*this.as_ptr()).never() }
            }
        }

        impl<T> UnsafeCppIterator<T> for $name<T> {}
    )*};
}

uninhabited_iterator!(InputIterator, "input iterators");
uninhabited_iterator!(OutputIterator, "output iterators");
uninhabited_iterator!(ForwardIterator, "forward iterators");
uninhabited_iterator!(UnsafeInputIterator, "input iterators");
uninhabited_iterator!(UnsafeOutputIterator, "output iterators");
uninhabited_iterator!(UnsafeForwardIterator, "forward iterators");

uninhabited_iterator_operators!(InputIterator, OutputIterator, ForwardIterator);
uninhabited_iterator_operators_unsafe!(
    UnsafeInputIterator,
    UnsafeOutputIterator,
    UnsafeForwardIterator
);

impl<T: ByteRepr> CppInputIterator<T> for InputIterator<T> {}
impl<T: ByteRepr> CppInputIterator<T> for ForwardIterator<T> {}
impl<T> UnsafeCppInputIterator<T> for UnsafeInputIterator<T> {}
impl<T> UnsafeCppInputIterator<T> for UnsafeForwardIterator<T> {}

pub enum BidirectionalIterator<T> {
    Map(Value<MapNode<T>>),
}

impl<T> crate::ZeroInitialization for BidirectionalIterator<T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> Default for BidirectionalIterator<T> {
    fn default() -> Self {
        Self::Map(MapNode::header())
    }
}

impl<T> Clone for BidirectionalIterator<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Map(node) => Self::Map(node.clone()),
        }
    }
}

impl<T: 'static> ByteRepr for BidirectionalIterator<T> {}

impl<T: 'static> crate::Cpp17EqualityComparable for BidirectionalIterator<T> {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(this, rhs));
    }
    fn is_equal(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Map(a), Self::Map(b)) => Rc::ptr_eq(a, b),
            })
        })
    }
}

impl<T: 'static> crate::NotEqualComparable for BidirectionalIterator<T> {
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(this, rhs));
    }
    fn is_not_equal(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Map(a), Self::Map(b)) => !Rc::ptr_eq(a, b),
            })
        })
    }
}

bidirectional_operators!(
    BidirectionalIterator<T>,
    |it| deref: match it {
        Self::Map(node) => MapNode::value(node),
    },
    next: match it {
        Self::Map(node) => *node = MapNode::next(node),
    },
    prev: match it {
        Self::Map(node) => *node = MapNode::prev(node),
    }
);

pub enum UnsafeBidirectionalIterator<T> {
    Map(*mut UnsafeMapNode<T>),
}

impl<T> Default for UnsafeBidirectionalIterator<T> {
    fn default() -> Self {
        Self::Map(std::ptr::null_mut())
    }
}

impl<T> Clone for UnsafeBidirectionalIterator<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Map(node) => Self::Map(*node),
        }
    }
}

impl<T> crate::Cpp17EqualityComparableUnsafe for UnsafeBidirectionalIterator<T> {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(this, rhs)) }
    }
    unsafe fn is_equal(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Map(a), Self::Map(b)) => a == b,
            }
        }
    }
}

impl<T> crate::NotEqualComparableUnsafe for UnsafeBidirectionalIterator<T> {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(this, rhs)) }
    }
    unsafe fn is_not_equal(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Map(a), Self::Map(b)) => a != b,
            }
        }
    }
}

bidirectional_operators_unsafe!(
    UnsafeBidirectionalIterator<T>,
    |it| deref: match it {
        Self::Map(node) => UnsafeMapNode::value(*node),
    },
    next: match it {
        Self::Map(node) => *node = UnsafeMapNode::next(*node),
    },
    prev: match it {
        Self::Map(node) => *node = UnsafeMapNode::prev(*node),
    }
);

macro_rules! random_access_iterator {
    ($name:ident, $ptr:ty, $null:expr, $offset:expr, $distance:expr) => {
        pub enum $name<T> {
            Vec($ptr),
        }

        impl<T> Default for $name<T> {
            fn default() -> Self {
                Self::Vec($null)
            }
        }

        impl<T> crate::ZeroInitialization for $name<T> {
            fn zero_init() -> Self {
                Self::default()
            }
        }

        impl<T> Clone for $name<T> {
            fn clone(&self) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec(p.clone()),
                }
            }
        }

        impl<T: 'static> ByteRepr for $name<T> {}

        impl<T> $name<T> {
            fn pointer(&self) -> $ptr {
                match self {
                    Self::Vec(p) => p.clone(),
                }
            }

            fn advanced(&self, n: isize) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec(($offset)(p, n)),
                }
            }

            fn distance(&self, from: &Self) -> isize {
                match (self, from) {
                    (Self::Vec(a), Self::Vec(b)) => ($distance)(a, b),
                }
            }
        }
    };
}

random_access_iterator!(
    RandomAccessIterator,
    Ptr<T>,
    Ptr::null(),
    |p: &Ptr<T>, n: isize| p.offset(n),
    |a: &Ptr<T>, b: &Ptr<T>| a.get_offset() as isize - b.get_offset() as isize
);

impl<T> RandomAccessIterator<T> {
    pub fn index(&self) -> usize {
        match self {
            Self::Vec(p) => p.get_offset(),
        }
    }
}

random_access_iterator!(
    UnsafeRandomAccessIterator,
    *mut T,
    std::ptr::null_mut(),
    |p: &*mut T, n: isize| p.wrapping_offset(n),
    |a: &*mut T, b: &*mut T| unsafe { a.offset_from(*b) }
);

bidirectional_operators!(
    RandomAccessIterator<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

impl<T: ByteRepr> CppRandomAccessIterator<T> for RandomAccessIterator<T> {}

impl<T: ByteRepr> AdditionAssignment<isize> for RandomAccessIterator<T> {
    type AdditionAssignmentResult = LvalueRef<Self>;

    fn addition_assignment(lhs: LvalueRef<Self>, rhs: LvalueRef<Const<isize>>) -> LvalueRef<Self> {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|it| *it = it.advanced(n));
        lhs
    }
}

impl<T: ByteRepr> SubtractionAssignment<isize> for RandomAccessIterator<T> {
    type SubtractionAssignmentResult = LvalueRef<Self>;

    fn subtraction_assignment(
        lhs: LvalueRef<Self>,
        rhs: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Self> {
        let n = rhs.as_pointer().read();
        lhs.as_pointer().with_mut(|it| *it = it.advanced(-n));
        lhs
    }
}

impl<T: ByteRepr> Addition<isize> for RandomAccessIterator<T> {
    type AdditionResult = Self;

    fn addition(__return: Ptr<Self>, lhs: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<isize>>) {
        let n = rhs.as_pointer().read();
        __return.write(lhs.as_pointer().with(|it| it.advanced(n)));
    }
}

impl<T: ByteRepr> Addition<RandomAccessIterator<T>> for isize {
    type AdditionResult = RandomAccessIterator<T>;

    fn addition(
        __return: Ptr<RandomAccessIterator<T>>,
        lhs: LvalueRef<Const<isize>>,
        rhs: LvalueRef<Const<RandomAccessIterator<T>>>,
    ) {
        let n = lhs.as_pointer().read();
        __return.write(rhs.as_pointer().with(|it| it.advanced(n)));
    }
}

impl<T: ByteRepr> Subtraction<isize> for RandomAccessIterator<T> {
    type SubtractionResult = Self;

    fn subtraction(__return: Ptr<Self>, lhs: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<isize>>) {
        let n = rhs.as_pointer().read();
        __return.write(lhs.as_pointer().with(|it| it.advanced(-n)));
    }
}

impl<T: ByteRepr> Subtraction for RandomAccessIterator<T> {
    type SubtractionResult = isize;

    fn subtraction(__return: Ptr<isize>, lhs: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(
            lhs.as_pointer()
                .with(|a| rhs.as_pointer().with(|b| a.distance(b))),
        );
    }
}

impl<T: ByteRepr> Subscripting<isize> for RandomAccessIterator<T> {
    type SubscriptingResult = LvalueRef<T>;

    fn subscripting(lhs: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<isize>>) -> LvalueRef<T> {
        let n = rhs.as_pointer().read();
        LvalueRef::bind(lhs.as_pointer().with(|it| it.advanced(n).pointer()))
    }
}

bidirectional_operators_unsafe!(
    UnsafeRandomAccessIterator<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

impl<T> UnsafeCppRandomAccessIterator<T> for UnsafeRandomAccessIterator<T> {}

impl<T> AdditionAssignmentUnsafe<isize> for UnsafeRandomAccessIterator<T> {
    type AdditionAssignmentResult = LvalueRefUnsafe<Self>;

    unsafe fn addition_assignment(
        lhs: LvalueRefUnsafe<Self>,
        rhs: LvalueRefUnsafe<Const<isize>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { *lhs.as_ptr() = (*lhs.as_ptr()).advanced(*rhs.as_const_ptr()) };
        lhs
    }
}

impl<T> SubtractionAssignmentUnsafe<isize> for UnsafeRandomAccessIterator<T> {
    type SubtractionAssignmentResult = LvalueRefUnsafe<Self>;

    unsafe fn subtraction_assignment(
        lhs: LvalueRefUnsafe<Self>,
        rhs: LvalueRefUnsafe<Const<isize>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { *lhs.as_ptr() = (*lhs.as_ptr()).advanced(-*rhs.as_const_ptr()) };
        lhs
    }
}

impl<T> AdditionUnsafe<isize> for UnsafeRandomAccessIterator<T> {
    type AdditionResult = Self;

    unsafe fn addition(
        __return: *mut Self,
        lhs: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<isize>>,
    ) {
        unsafe { __return.write((*lhs.as_const_ptr()).advanced(*rhs.as_const_ptr())) }
    }
}

impl<T> AdditionUnsafe<UnsafeRandomAccessIterator<T>> for isize {
    type AdditionResult = UnsafeRandomAccessIterator<T>;

    unsafe fn addition(
        __return: *mut UnsafeRandomAccessIterator<T>,
        lhs: LvalueRefUnsafe<Const<isize>>,
        rhs: LvalueRefUnsafe<Const<UnsafeRandomAccessIterator<T>>>,
    ) {
        unsafe { __return.write((*rhs.as_const_ptr()).advanced(*lhs.as_const_ptr())) }
    }
}

impl<T> SubtractionUnsafe<isize> for UnsafeRandomAccessIterator<T> {
    type SubtractionResult = Self;

    unsafe fn subtraction(
        __return: *mut Self,
        lhs: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<isize>>,
    ) {
        unsafe { __return.write((*lhs.as_const_ptr()).advanced(-*rhs.as_const_ptr())) }
    }
}

impl<T> SubtractionUnsafe for UnsafeRandomAccessIterator<T> {
    type SubtractionResult = isize;

    unsafe fn subtraction(
        __return: *mut isize,
        lhs: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write((*lhs.as_const_ptr()).distance(&*rhs.as_const_ptr())) }
    }
}

impl<T> SubscriptingUnsafe<isize> for UnsafeRandomAccessIterator<T> {
    type SubscriptingResult = LvalueRefUnsafe<T>;

    unsafe fn subscripting(
        lhs: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<isize>>,
    ) -> LvalueRefUnsafe<T> {
        LvalueRefUnsafe::bind(
            unsafe { (*lhs.as_const_ptr()).advanced(*rhs.as_const_ptr()) }.pointer(),
        )
    }
}

crate::constructor::impl_trivial_copy_move!(
    <T> BidirectionalIterator<T>, <T> RandomAccessIterator<T>,
    <T> UnsafeBidirectionalIterator<T>, <T> UnsafeRandomAccessIterator<T>,
);

impl<T: ByteRepr> crate::Cpp17EqualityComparable for RandomAccessIterator<T> {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(this, rhs));
    }
    fn is_equal(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Vec(a), Self::Vec(b)) => a == b,
            })
        })
    }
}

impl<T: ByteRepr> crate::NotEqualComparable for RandomAccessIterator<T> {
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(this, rhs));
    }
    fn is_not_equal(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Vec(a), Self::Vec(b)) => a != b,
            })
        })
    }
}

impl<T: ByteRepr> LessThanComparable for RandomAccessIterator<T> {
    type Result = bool;
    fn less(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_less(this, rhs));
    }
    fn is_less(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Vec(a), Self::Vec(b)) => a < b,
            })
        })
    }
}

impl<T: ByteRepr> GreaterThanComparable for RandomAccessIterator<T> {
    type GreaterResult = bool;
    fn greater(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_greater(this, rhs));
    }
    fn is_greater(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Vec(a), Self::Vec(b)) => a > b,
            })
        })
    }
}

impl<T: ByteRepr> LessEqualComparable for RandomAccessIterator<T> {
    type LessEqualResult = bool;
    fn less_equal(__return: Ptr<bool>, this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) {
        __return.write(Self::is_less_equal(this, rhs));
    }
    fn is_less_equal(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Vec(a), Self::Vec(b)) => a <= b,
            })
        })
    }
}

impl<T: ByteRepr> GreaterEqualComparable for RandomAccessIterator<T> {
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<bool>,
        this: LvalueRef<Const<Self>>,
        rhs: LvalueRef<Const<Self>>,
    ) {
        __return.write(Self::is_greater_equal(this, rhs));
    }
    fn is_greater_equal(this: LvalueRef<Const<Self>>, rhs: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|a| {
            rhs.as_pointer().with(|b| match (a, b) {
                (Self::Vec(a), Self::Vec(b)) => a >= b,
            })
        })
    }
}

impl<T> crate::Cpp17EqualityComparableUnsafe for UnsafeRandomAccessIterator<T> {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(this, rhs)) }
    }
    unsafe fn is_equal(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Vec(a), Self::Vec(b)) => a == b,
            }
        }
    }
}

impl<T> crate::NotEqualComparableUnsafe for UnsafeRandomAccessIterator<T> {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(this, rhs)) }
    }
    unsafe fn is_not_equal(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Vec(a), Self::Vec(b)) => a != b,
            }
        }
    }
}

impl<T> LessThanComparableUnsafe for UnsafeRandomAccessIterator<T> {
    type Result = bool;
    unsafe fn less(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_less(this, rhs)) }
    }
    unsafe fn is_less(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Vec(a), Self::Vec(b)) => a < b,
            }
        }
    }
}

impl<T> GreaterThanComparableUnsafe for UnsafeRandomAccessIterator<T> {
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_greater(this, rhs)) }
    }
    unsafe fn is_greater(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Vec(a), Self::Vec(b)) => a > b,
            }
        }
    }
}

impl<T> LessEqualComparableUnsafe for UnsafeRandomAccessIterator<T> {
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_less_equal(this, rhs)) }
    }
    unsafe fn is_less_equal(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Vec(a), Self::Vec(b)) => a <= b,
            }
        }
    }
}

impl<T> GreaterEqualComparableUnsafe for UnsafeRandomAccessIterator<T> {
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_greater_equal(this, rhs)) }
    }
    unsafe fn is_greater_equal(
        this: LvalueRefUnsafe<Const<Self>>,
        rhs: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe {
            match (&*this.as_const_ptr(), &*rhs.as_const_ptr()) {
                (Self::Vec(a), Self::Vec(b)) => a >= b,
            }
        }
    }
}

pub trait IterStep: Clone {
    type Var;
    fn iter_var(self) -> Self::Var;
    fn iter_not_equal(cur: &Self::Var, end: &Self::Var) -> bool;
    fn iter_next(cur: &mut Self::Var) -> Self;
}

fn postfix_increment<I: Clone + PostfixIncrement<PostfixIncrementResult = I>>(cur: &Value<I>) -> I {
    let old: Value<I> = Rc::new(RefCell::new(cur.borrow().clone()));
    PostfixIncrement::postfix_increment(
        crate::AsPointer::<I>::as_pointer(&old),
        LvalueRef::<I>::bind(crate::AsPointer::<I>::as_pointer(cur)),
    );
    old.borrow().clone()
}

macro_rules! iter_step {
    ($name:ty) => {
        impl<T: ByteRepr> IterStep for $name
        where
            $name: CppIterator<T> + EqualityComparable,
        {
            type Var = Value<Self>;
            fn iter_var(self) -> Self::Var {
                Rc::new(RefCell::new(self))
            }
            fn iter_not_equal(cur: &Self::Var, end: &Self::Var) -> bool {
                <Self as crate::NotEqualComparable>::is_not_equal(
                    LvalueRef::<Const<Self>>::bind(crate::AsPointer::<Self>::as_pointer(cur)),
                    LvalueRef::<Const<Self>>::bind(crate::AsPointer::<Self>::as_pointer(end)),
                )
            }
            fn iter_next(cur: &mut Self::Var) -> Self {
                postfix_increment(cur)
            }
        }
    };
}

macro_rules! iter_step_unsafe {
    ($name:ty) => {
        impl<T> IterStep for $name
        where
            $name: UnsafeCppIterator<T> + EqualityComparableUnsafe,
        {
            type Var = Self;
            fn iter_var(self) -> Self::Var {
                self
            }
            fn iter_not_equal(cur: &Self::Var, end: &Self::Var) -> bool {
                unsafe {
                    <Self as crate::NotEqualComparableUnsafe>::is_not_equal(
                        LvalueRefUnsafe::<Const<Self>>::bind(&raw const *cur),
                        LvalueRefUnsafe::<Const<Self>>::bind(&raw const *end),
                    )
                }
            }
            fn iter_next(cur: &mut Self::Var) -> Self {
                let mut old = std::mem::MaybeUninit::<Self>::uninit();
                unsafe {
                    PostfixIncrementUnsafe::postfix_increment(
                        old.as_mut_ptr(),
                        LvalueRefUnsafe::<Self>::bind(&raw mut *cur),
                    );
                    old.assume_init()
                }
            }
        }
    };
}

iter_step!(Ptr<T>);
iter_step_unsafe!(*mut T);
iter_step_unsafe!(*const T);
iter_step!(InputIterator<T>);
iter_step!(ForwardIterator<T>);
iter_step_unsafe!(UnsafeInputIterator<T>);
iter_step_unsafe!(UnsafeForwardIterator<T>);
iter_step!(BidirectionalIterator<T>);
iter_step_unsafe!(UnsafeBidirectionalIterator<T>);
iter_step!(RandomAccessIterator<T>);
iter_step_unsafe!(UnsafeRandomAccessIterator<T>);

pub struct IterRange<I: IterStep> {
    cur: I::Var,
    end: I::Var,
}

impl<I: IterStep> IterRange<I> {
    pub fn new(cur: I, end: I) -> Self {
        Self {
            cur: cur.iter_var(),
            end: end.iter_var(),
        }
    }
}

impl<I: IterStep> Iterator for IterRange<I> {
    type Item = I;

    fn next(&mut self) -> Option<I> {
        if !I::iter_not_equal(&self.cur, &self.end) {
            return None;
        }
        Some(I::iter_next(&mut self.cur))
    }
}

pub trait CppRange {
    type Iter;
    fn begin(&self) -> Self::Iter;
    fn end(&self) -> Self::Iter;
}

impl<T> CppRange for Vec<T> {
    type Iter = UnsafeRandomAccessIterator<T>;
    fn begin(&self) -> Self::Iter {
        UnsafeRandomAccessIterator::Vec(self.as_ptr().cast_mut())
    }
    fn end(&self) -> Self::Iter {
        UnsafeRandomAccessIterator::Vec(self.as_ptr().wrapping_add(self.len()).cast_mut())
    }
}

impl<T> CppRange for Ptr<T> {
    type Iter = RandomAccessIterator<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIterator::Vec(self.clone())
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIterator::Vec(self.to_end())
    }
}
