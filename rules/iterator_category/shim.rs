// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::convert::Infallible;
use std::marker::PhantomData;

use std::rc::Rc;

use crate::{
    DefaultConstructible, DefaultConstructibleUnsafe,
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe, Swappable,
    SwappableUnsafe,
    Addition, AdditionAssignment, AdditionAssignmentUnsafe, AdditionUnsafe, ByteRepr, Const,
    Destructible, DestructibleUnsafe, EqualityComparable, EqualityComparableUnsafe,
    Indirection, IndirectionUnsafe, LvalueRef,
    LvalueRefUnsafe, MapNode, PostfixDecrement, PostfixDecrementUnsafe, PostfixIncrement,
    PostfixIncrementUnsafe, PrefixDecrement, PrefixDecrementUnsafe, PrefixIncrement,
    PrefixIncrementUnsafe, Ptr, Subscripting, SubscriptingUnsafe, Subtraction,
    SubtractionAssignment, SubtractionAssignmentUnsafe, SubtractionUnsafe, TotallyOrdered,
    TotallyOrderedUnsafe, UnsafeMapNode, Value,
};

pub trait CppIterator<T: ByteRepr>:
    CopyConstructible
    + CopyAssignable
    + Destructible
    + Swappable
    + ByteRepr
    + Indirection<IndirectionResult = LvalueRef<T>>
    + PrefixIncrement<PrefixIncrementResult = LvalueRef<Self>>
    + PostfixIncrement<PostfixIncrementResult = Self>
{
}

pub trait CppInputIterator<T: ByteRepr>: CppIterator<T> + EqualityComparable {}

pub trait CppBidirectionalIterator<T: ByteRepr>:
    CppInputIterator<T>
    + DefaultConstructible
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
    CopyConstructibleUnsafe
    + CopyAssignableUnsafe
    + DestructibleUnsafe
    + SwappableUnsafe
    + IndirectionUnsafe<IndirectionResult = LvalueRefUnsafe<T>>
    + PrefixIncrementUnsafe<PrefixIncrementResult = LvalueRefUnsafe<Self>>
    + PostfixIncrementUnsafe<PostfixIncrementResult = Self>
{
}

pub trait UnsafeCppInputIterator<T>: UnsafeCppIterator<T> + EqualityComparableUnsafe {}

pub trait UnsafeCppBidirectionalIterator<T>:
    UnsafeCppInputIterator<T>
    + DefaultConstructibleUnsafe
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
        step_operators!(@impl prefix_increment postfix_increment $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators!(@impl prefix_decrement postfix_decrement $($rest)*);
    };
    (@impl $prefix_fn:ident $postfix_fn:ident $ty:ty, |$it:ident| $step:expr) => {
        crate::operators!(
            <T: ByteRepr> $ty,
            $prefix_fn = |this| -> LvalueRef<Self> {
                this.with_mut(|$it: &mut Self| $step);
                LvalueRef::bind(this)
            },
            $postfix_fn = |__return, this| -> Self {
                __return.write(this.with_mut(|$it: &mut Self| {
                    let old = $it.clone();
                    $step;
                    old
                }));
            },
        );
    };
}

macro_rules! step_operators_unsafe {
    (increment $($rest:tt)*) => {
        step_operators_unsafe!(@impl prefix_increment postfix_increment $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators_unsafe!(@impl prefix_decrement postfix_decrement $($rest)*);
    };
    (@impl $prefix_fn:ident $postfix_fn:ident $ty:ty, |$it:ident| $step:expr) => {
        crate::operators_unsafe!(
            <T> $ty,
            $prefix_fn = |this| -> LvalueRefUnsafe<Self> {
                let $it: &mut Self = unsafe { &mut *this };
                $step;
                LvalueRefUnsafe::bind(this)
            },
            $postfix_fn = |__return, this| -> Self {
                let $it: &mut Self = unsafe { &mut *this };
                let old = $it.clone();
                $step;
                unsafe { __return.write(old) };
            },
        );
    };
}

macro_rules! bidirectional_operators {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        crate::operators!(
            <T: ByteRepr> $ty,
            indirection = |this| -> LvalueRef<T> { LvalueRef::bind(this.with(|$it: &Self| $deref)) },
        );

        step_operators!(increment $ty, |$it| $next);
        step_operators!(decrement $ty, |$it| $prev);

        impl<T: ByteRepr> CppIterator<T> for $ty {}
        impl<T: ByteRepr> CppInputIterator<T> for $ty {}
        impl<T: ByteRepr> CppBidirectionalIterator<T> for $ty {}
    };
}

macro_rules! bidirectional_operators_unsafe {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        crate::operators_unsafe!(
            <T> $ty,
            indirection = |this| -> LvalueRefUnsafe<T> {
                let $it: &Self = unsafe { &*this };
                LvalueRefUnsafe::bind($deref)
            },
        );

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

        crate::operators!(
            <T: 'static> $name<T>,
            is_equal = |this, _rhs| this.with(|it| it.never()),
            is_not_equal = |this, _rhs| this.with(|it| it.never()),
        );

        crate::operators_unsafe!(
            <T> $name<T>,
            is_equal = |this, _rhs| unsafe { (*this).never() },
            is_not_equal = |this, _rhs| unsafe { (*this).never() },
        );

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

        impl<T: 'static> crate::MoveAssignable for $name<T> {
            fn move_assign(this: Ptr<Self>, _: crate::RvalueRef<Self>) -> Ptr<Self> {
                this.with(|it| it.never())
            }
        }

        impl<T: 'static> crate::CopyAssignable for $name<T> {
            fn copy_assign(this: Ptr<Self>, _: LvalueRef<Const<Self>>) -> Ptr<Self> {
                this.with(|it| it.never())
            }
        }

        impl<T: 'static> crate::Swappable for $name<T> {
            fn swap(this: LvalueRef<Self>, _: LvalueRef<Self>) {
                this.as_pointer().with(|it| it.never())
            }
        }

        impl<T> crate::MoveAssignableUnsafe for $name<T> {
            unsafe fn move_assign(this: *mut Self, _: crate::RvalueRefUnsafe<Self>) -> *mut Self {
                unsafe { (*this).never() }
            }
        }

        impl<T> crate::CopyAssignableUnsafe for $name<T> {
            unsafe fn copy_assign(this: *mut Self, _: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
                unsafe { (*this).never() }
            }
        }

        impl<T> crate::SwappableUnsafe for $name<T> {
            unsafe fn swap(this: LvalueRefUnsafe<Self>, _: LvalueRefUnsafe<Self>) {
                unsafe { (*this.as_ptr()).never() }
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
        crate::operators!(
            <T: ByteRepr> $name<T>,
            indirection = |this| -> LvalueRef<T> { this.with(|it| it.never()) },
            prefix_increment = |this| -> LvalueRef<Self> { this.with(|it| it.never()) },
            postfix_increment = |_return, this| -> Self { this.with(|it| it.never()) },
        );

        impl<T: ByteRepr> CppIterator<T> for $name<T> {}
    )*};
}

macro_rules! uninhabited_iterator_operators_unsafe {
    ($($name:ident),*) => {$(
        crate::operators_unsafe!(
            <T> $name<T>,
            indirection = |this| -> LvalueRefUnsafe<T> { unsafe { (*this).never() } },
            prefix_increment = |this| -> LvalueRefUnsafe<Self> { unsafe { (*this).never() } },
            postfix_increment = |_return, this| -> Self { unsafe { (*this).never() } },
        );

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

impl<T: 'static> crate::Constructor<()> for BidirectionalIterator<T> {
    fn constructor(this: Ptr<Self>, _: ()) {
        this.write(Self::default());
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

crate::operators!(
    <T: 'static> BidirectionalIterator<T>,
    is_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Map(a), Self::Map(b)) => Rc::ptr_eq(a, b),
        })
    }),
    is_not_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Map(a), Self::Map(b)) => !Rc::ptr_eq(a, b),
        })
    }),
);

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

impl<T> crate::ConstructorUnsafe<()> for UnsafeBidirectionalIterator<T> {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, Self::default()) }
    }
}

impl<T> crate::ZeroInitializationUnsafe for UnsafeBidirectionalIterator<T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> Clone for UnsafeBidirectionalIterator<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Map(node) => Self::Map(*node),
        }
    }
}

crate::operators_unsafe!(
    <T> UnsafeBidirectionalIterator<T>,
    is_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Map(a), Self::Map(b)) => a == b,
        }
    },
    is_not_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Map(a), Self::Map(b)) => a != b,
        }
    },
);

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

        impl<T: 'static> crate::Constructor<()> for $name<T> {
            fn constructor(this: Ptr<Self>, _: ()) {
                this.write(Self::default());
            }
        }

        impl<T> crate::ConstructorUnsafe<()> for $name<T> {
            unsafe fn constructor(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, Self::default()) }
            }
        }

        impl<T> crate::ZeroInitialization for $name<T> {
            fn zero_init() -> Self {
                Self::default()
            }
        }

        impl<T> crate::ZeroInitializationUnsafe for $name<T> {
            unsafe fn zero_init() -> Self {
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

crate::operators!(
    <T: ByteRepr> RandomAccessIterator<T>,
    isize,
    addition_assignment = |lhs, rhs| -> LvalueRef<Self> {
        let n = rhs.read();
        lhs.with_mut(|it| *it = it.advanced(n));
        LvalueRef::bind(lhs)
    },
    subtraction_assignment = |lhs, rhs| -> LvalueRef<Self> {
        let n = rhs.read();
        lhs.with_mut(|it| *it = it.advanced(-n));
        LvalueRef::bind(lhs)
    },
    addition = |__return, lhs, rhs| -> Self {
        let n = rhs.read();
        __return.write(lhs.with(|it| it.advanced(n)));
    },
    subtraction = |__return, lhs, rhs| -> Self {
        let n = rhs.read();
        __return.write(lhs.with(|it| it.advanced(-n)));
    },
    subscripting = |lhs, rhs| -> LvalueRef<T> {
        let n = rhs.read();
        LvalueRef::bind(lhs.with(|it| it.advanced(n).pointer()))
    },
);

crate::operators!(
    <T: ByteRepr> isize,
    RandomAccessIterator<T>,
    addition = |__return, lhs, rhs| -> RandomAccessIterator<T> {
        let n = lhs.read();
        __return.write(rhs.with(|it| it.advanced(n)));
    },
);

bidirectional_operators_unsafe!(
    UnsafeRandomAccessIterator<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

impl<T> UnsafeCppRandomAccessIterator<T> for UnsafeRandomAccessIterator<T> {}

crate::operators_unsafe!(
    <T> UnsafeRandomAccessIterator<T>,
    isize,
    addition_assignment = |lhs, rhs| -> LvalueRefUnsafe<Self> {
        unsafe { *lhs = (*lhs).advanced(*rhs) };
        LvalueRefUnsafe::bind(lhs)
    },
    subtraction_assignment = |lhs, rhs| -> LvalueRefUnsafe<Self> {
        unsafe { *lhs = (*lhs).advanced(-*rhs) };
        LvalueRefUnsafe::bind(lhs)
    },
    addition = |__return, lhs, rhs| -> Self { unsafe { __return.write((*lhs).advanced(*rhs)) } },
    subtraction = |__return, lhs, rhs| -> Self {
        unsafe { __return.write((*lhs).advanced(-*rhs)) }
    },
    subscripting = |lhs, rhs| -> LvalueRefUnsafe<T> {
        LvalueRefUnsafe::bind(unsafe { (*lhs).advanced(*rhs) }.pointer())
    },
);

crate::operators_unsafe!(
    <T> isize,
    UnsafeRandomAccessIterator<T>,
    addition = |__return, lhs, rhs| -> UnsafeRandomAccessIterator<T> {
        unsafe { __return.write((*rhs).advanced(*lhs)) }
    },
);

crate::constructor::impl_trivial_copy_move!(
    <T> BidirectionalIterator<T>, <T> RandomAccessIterator<T>,
    <T> UnsafeBidirectionalIterator<T>, <T> UnsafeRandomAccessIterator<T>,
);

crate::operators!(
    <T: ByteRepr> RandomAccessIterator<T>,
    subtraction = |__return, this, rhs| -> isize {
        __return.write(this.with(|a| rhs.with(|b| a.distance(b))));
    },
    is_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a == b,
        })
    }),
    is_not_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a != b,
        })
    }),
    is_less = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a < b,
        })
    }),
    is_greater = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a > b,
        })
    }),
    is_less_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a <= b,
        })
    }),
    is_greater_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a >= b,
        })
    }),
);

crate::operators_unsafe!(
    <T> UnsafeRandomAccessIterator<T>,
    subtraction = |__return, this, rhs| -> isize {
        unsafe { __return.write((*this).distance(&*rhs)) }
    },
    is_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a == b,
        }
    },
    is_not_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a != b,
        }
    },
    is_less = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a < b,
        }
    },
    is_greater = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a > b,
        }
    },
    is_less_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a <= b,
        }
    },
    is_greater_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a >= b,
        }
    },
);

pub struct Iterator<I: Destructible + ByteRepr, S: Destructible + ByteRepr = I> {
    begin: Value<I>,
    end: Value<S>,
    started: bool,
}

impl<I: Destructible + ByteRepr, S: Destructible + ByteRepr> Iterator<I, S> {
    pub fn new(begin: I, end: S) -> Self {
        Self {
            begin: Rc::new(RefCell::new(begin)),
            end: Rc::new(RefCell::new(end)),
            started: false,
        }
    }
}

impl<I, S> std::iter::Iterator for Iterator<I, S>
where
    I: Destructible + PrefixIncrement + crate::NotEqualComparable<S>,
    S: Destructible + ByteRepr,
{
    type Item = Ptr<I>;

    fn next(&mut self) -> Option<Ptr<I>> {
        let begin = crate::AsPointer::<I>::as_pointer(&self.begin);
        if std::mem::replace(&mut self.started, true) {
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(begin.clone()));
        }
        let end = crate::AsPointer::<S>::as_pointer(&self.end);
        if !crate::NotEqualComparable::is_not_equal(
            LvalueRef::<Const<I>>::bind(begin.clone()),
            LvalueRef::<Const<S>>::bind(end),
        ) {
            return None;
        }
        Some(begin)
    }
}

impl<I: Destructible + ByteRepr, S: Destructible + ByteRepr> Drop for Iterator<I, S> {
    fn drop(&mut self) {
        Destructible::destroy(crate::AsPointer::<S>::as_pointer(&self.end));
        Destructible::destroy(crate::AsPointer::<I>::as_pointer(&self.begin));
    }
}

pub struct IteratorUnsafe<I: DestructibleUnsafe, S: DestructibleUnsafe = I> {
    begin: I,
    end: S,
    started: bool,
}

impl<I: DestructibleUnsafe, S: DestructibleUnsafe> IteratorUnsafe<I, S> {
    pub fn new(begin: I, end: S) -> Self {
        Self {
            begin,
            end,
            started: false,
        }
    }
}

impl<I, S> std::iter::Iterator for IteratorUnsafe<I, S>
where
    I: DestructibleUnsafe + PrefixIncrementUnsafe + crate::NotEqualComparableUnsafe<S>,
    S: DestructibleUnsafe,
{
    type Item = *mut I;

    fn next(&mut self) -> Option<*mut I> {
        let begin = &raw mut self.begin;
        unsafe {
            if std::mem::replace(&mut self.started, true) {
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(begin));
            }
            if !crate::NotEqualComparableUnsafe::is_not_equal(
                LvalueRefUnsafe::<Const<I>>::bind(begin),
                LvalueRefUnsafe::<Const<S>>::bind(&raw const self.end),
            ) {
                return None;
            }
        }
        Some(begin)
    }
}

impl<I: DestructibleUnsafe, S: DestructibleUnsafe> Drop for IteratorUnsafe<I, S> {
    fn drop(&mut self) {
        unsafe {
            DestructibleUnsafe::destroy(&raw mut self.end);
            DestructibleUnsafe::destroy(&raw mut self.begin);
        }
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
