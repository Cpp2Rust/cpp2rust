// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::convert::Infallible;
use std::marker::PhantomData;

use std::rc::Rc;

use crate::{
    ByteRepr, Const, EqualityComparable, EqualityComparableUnsafe, GreaterEqualComparable,
    GreaterEqualComparableUnsafe, GreaterThanComparable, GreaterThanComparableUnsafe,
    LessEqualComparable, LessEqualComparableUnsafe, LessThanComparable, LessThanComparableUnsafe,
    LvalueRef, LvalueRefUnsafe, MapNode, MapNodeUnsafe, PostfixDec, PostfixInc, PrefixDec,
    PrefixInc, Ptr, TotallyOrdered, TotallyOrderedUnsafe, Value,
};

pub trait CppIterator<T>: Clone {
    fn iter_deref(&self) -> Ptr<T>;
    fn iter_inc(&mut self) -> &mut Self;
    fn iter_post_inc(&mut self) -> Self;
}

pub trait CppInputIterator<T>: CppIterator<T> + EqualityComparable {}

pub trait CppBidirectionalIterator<T>: CppInputIterator<T> {
    fn iter_dec(&mut self) -> &mut Self;
    fn iter_post_dec(&mut self) -> Self;
}

pub trait CppRandomAccessIterator<T>: CppBidirectionalIterator<T> + TotallyOrdered {
    fn iter_add(&self, n: isize) -> Self;
    fn iter_add_assign(&mut self, n: isize) -> Self;
    fn iter_distance(&self, from: &Self) -> isize;
    fn iter_at(&self, n: isize) -> Ptr<T>;
}

pub trait CppIteratorUnsafe<T>: Clone {
    fn iter_deref(&self) -> *mut T;
    fn iter_inc(&mut self) -> &mut Self;
    fn iter_post_inc(&mut self) -> Self;
}

pub trait CppInputIteratorUnsafe<T>: CppIteratorUnsafe<T> + EqualityComparableUnsafe {}

pub trait CppBidirectionalIteratorUnsafe<T>: CppInputIteratorUnsafe<T> {
    fn iter_dec(&mut self) -> &mut Self;
    fn iter_post_dec(&mut self) -> Self;
}

pub trait CppRandomAccessIteratorUnsafe<T>:
    CppBidirectionalIteratorUnsafe<T> + TotallyOrderedUnsafe
{
    fn iter_add(&self, n: isize) -> Self;
    fn iter_add_assign(&mut self, n: isize) -> Self;
    fn iter_distance(&self, from: &Self) -> isize;
    fn iter_at(&self, n: isize) -> *mut T;
}

impl<T> CppIterator<T> for Ptr<T> {
    fn iter_deref(&self) -> Ptr<T> {
        self.clone()
    }
    fn iter_inc(&mut self) -> &mut Self {
        PrefixInc::prefix_inc(self)
    }
    fn iter_post_inc(&mut self) -> Self {
        PostfixInc::postfix_inc(self)
    }
}

impl<T: ByteRepr> CppInputIterator<T> for Ptr<T> {}

impl<T: ByteRepr> CppBidirectionalIterator<T> for Ptr<T> {
    fn iter_dec(&mut self) -> &mut Self {
        PrefixDec::prefix_dec(self)
    }
    fn iter_post_dec(&mut self) -> Self {
        PostfixDec::postfix_dec(self)
    }
}

impl<T: ByteRepr> CppRandomAccessIterator<T> for Ptr<T> {
    fn iter_add(&self, n: isize) -> Self {
        self.offset(n)
    }
    fn iter_add_assign(&mut self, n: isize) -> Self {
        *self = self.offset(n);
        self.clone()
    }
    fn iter_distance(&self, from: &Self) -> isize {
        self.get_offset() as isize - from.get_offset() as isize
    }
    fn iter_at(&self, n: isize) -> Ptr<T> {
        self.offset(n)
    }
}

macro_rules! raw_pointer_iterator {
    ($ptr:ty, $deref:expr) => {
        impl<T> CppIteratorUnsafe<T> for $ptr {
            fn iter_deref(&self) -> *mut T {
                $deref(*self)
            }
            fn iter_inc(&mut self) -> &mut Self {
                *self = self.wrapping_add(1);
                self
            }
            fn iter_post_inc(&mut self) -> Self {
                let old = *self;
                *self = self.wrapping_add(1);
                old
            }
        }

        impl<T> CppInputIteratorUnsafe<T> for $ptr {}

        impl<T> CppBidirectionalIteratorUnsafe<T> for $ptr {
            fn iter_dec(&mut self) -> &mut Self {
                *self = self.wrapping_sub(1);
                self
            }
            fn iter_post_dec(&mut self) -> Self {
                let old = *self;
                *self = self.wrapping_sub(1);
                old
            }
        }

        impl<T> CppRandomAccessIteratorUnsafe<T> for $ptr {
            fn iter_add(&self, n: isize) -> Self {
                self.wrapping_offset(n)
            }
            fn iter_add_assign(&mut self, n: isize) -> Self {
                *self = self.wrapping_offset(n);
                *self
            }
            fn iter_distance(&self, from: &Self) -> isize {
                unsafe { self.offset_from(*from) }
            }
            fn iter_at(&self, n: isize) -> *mut T {
                $deref(self.wrapping_offset(n))
            }
        }
    };
}

raw_pointer_iterator!(*mut T, |p: *mut T| p);
raw_pointer_iterator!(*const T, |p: *const T| p.cast_mut());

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

macro_rules! uninhabited_iterator_ops {
    ($name:ident, $iter:ident, $ptr:ty) => {
        impl<T> $iter<T> for $name<T> {
            fn iter_deref(&self) -> $ptr {
                self.never()
            }
            fn iter_inc(&mut self) -> &mut Self {
                self.never()
            }
            fn iter_post_inc(&mut self) -> Self {
                self.never()
            }
        }
    };
}

uninhabited_iterator!(InputIterator, "input iterators");
uninhabited_iterator!(OutputIterator, "output iterators");
uninhabited_iterator!(ForwardIterator, "forward iterators");
uninhabited_iterator!(InputIteratorUnsafe, "input iterators");
uninhabited_iterator!(OutputIteratorUnsafe, "output iterators");
uninhabited_iterator!(ForwardIteratorUnsafe, "forward iterators");

uninhabited_iterator_ops!(InputIterator, CppIterator, Ptr<T>);
uninhabited_iterator_ops!(OutputIterator, CppIterator, Ptr<T>);
uninhabited_iterator_ops!(ForwardIterator, CppIterator, Ptr<T>);
uninhabited_iterator_ops!(InputIteratorUnsafe, CppIteratorUnsafe, *mut T);
uninhabited_iterator_ops!(OutputIteratorUnsafe, CppIteratorUnsafe, *mut T);
uninhabited_iterator_ops!(ForwardIteratorUnsafe, CppIteratorUnsafe, *mut T);

impl<T: 'static> CppInputIterator<T> for InputIterator<T> {}
impl<T: 'static> CppInputIterator<T> for ForwardIterator<T> {}
impl<T> CppInputIteratorUnsafe<T> for InputIteratorUnsafe<T> {}
impl<T> CppInputIteratorUnsafe<T> for ForwardIteratorUnsafe<T> {}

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

impl<T> CppIterator<T> for BidirectionalIterator<T> {
    fn iter_deref(&self) -> Ptr<T> {
        match self {
            Self::Map(node) => MapNode::value(node),
        }
    }
    fn iter_inc(&mut self) -> &mut Self {
        match self {
            Self::Map(node) => *node = MapNode::next(node),
        }
        self
    }
    fn iter_post_inc(&mut self) -> Self {
        let old = self.clone();
        self.iter_inc();
        old
    }
}

impl<T: 'static> CppInputIterator<T> for BidirectionalIterator<T> {}

impl<T: 'static> CppBidirectionalIterator<T> for BidirectionalIterator<T> {
    fn iter_dec(&mut self) -> &mut Self {
        match self {
            Self::Map(node) => *node = MapNode::prev(node),
        }
        self
    }
    fn iter_post_dec(&mut self) -> Self {
        let old = self.clone();
        self.iter_dec();
        old
    }
}

pub enum BidirectionalIteratorUnsafe<T> {
    Map(*mut MapNodeUnsafe<T>),
}

impl<T> Default for BidirectionalIteratorUnsafe<T> {
    fn default() -> Self {
        Self::Map(std::ptr::null_mut())
    }
}

impl<T> Clone for BidirectionalIteratorUnsafe<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Map(node) => Self::Map(*node),
        }
    }
}

impl<T> crate::Cpp17EqualityComparableUnsafe for BidirectionalIteratorUnsafe<T> {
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

impl<T> crate::NotEqualComparableUnsafe for BidirectionalIteratorUnsafe<T> {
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

impl<T> CppIteratorUnsafe<T> for BidirectionalIteratorUnsafe<T> {
    fn iter_deref(&self) -> *mut T {
        match self {
            Self::Map(node) => MapNodeUnsafe::value(*node),
        }
    }
    fn iter_inc(&mut self) -> &mut Self {
        match self {
            Self::Map(node) => *node = MapNodeUnsafe::next(*node),
        }
        self
    }
    fn iter_post_inc(&mut self) -> Self {
        let old = self.clone();
        self.iter_inc();
        old
    }
}

impl<T> CppInputIteratorUnsafe<T> for BidirectionalIteratorUnsafe<T> {}

impl<T> CppBidirectionalIteratorUnsafe<T> for BidirectionalIteratorUnsafe<T> {
    fn iter_dec(&mut self) -> &mut Self {
        match self {
            Self::Map(node) => *node = MapNodeUnsafe::prev(*node),
        }
        self
    }
    fn iter_post_dec(&mut self) -> Self {
        let old = self.clone();
        self.iter_dec();
        old
    }
}

macro_rules! random_access_iterator {
    ($name:ident, $ptr:ty, $iter:ident, $input:ident, $bidi:ident, $random:ident, $eq:ident, $ord:ident, $null:expr) => {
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

        impl<T> $iter<T> for $name<T> {
            fn iter_deref(&self) -> $ptr {
                match self {
                    Self::Vec(p) => $iter::<T>::iter_deref(p),
                }
            }
            fn iter_inc(&mut self) -> &mut Self {
                match self {
                    Self::Vec(p) => {
                        $iter::<T>::iter_inc(p);
                    }
                }
                self
            }
            fn iter_post_inc(&mut self) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec($iter::<T>::iter_post_inc(p)),
                }
            }
        }

        impl<T> $input<T> for $name<T>
        where
            $ptr: $input<T>,
            Self: $eq,
        {
        }

        impl<T> $bidi<T> for $name<T>
        where
            $ptr: $bidi<T>,
            Self: $eq,
        {
            fn iter_dec(&mut self) -> &mut Self {
                match self {
                    Self::Vec(p) => {
                        $bidi::<T>::iter_dec(p);
                    }
                }
                self
            }
            fn iter_post_dec(&mut self) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec($bidi::<T>::iter_post_dec(p)),
                }
            }
        }

        impl<T> $random<T> for $name<T>
        where
            $ptr: $random<T>,
            Self: $ord,
        {
            fn iter_add(&self, n: isize) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec($random::<T>::iter_add(p, n)),
                }
            }
            fn iter_add_assign(&mut self, n: isize) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec($random::<T>::iter_add_assign(p, n)),
                }
            }
            fn iter_distance(&self, from: &Self) -> isize {
                match (self, from) {
                    (Self::Vec(a), Self::Vec(b)) => $random::<T>::iter_distance(a, b),
                }
            }
            fn iter_at(&self, n: isize) -> $ptr {
                match self {
                    Self::Vec(p) => $random::<T>::iter_at(p, n),
                }
            }
        }
    };
}

random_access_iterator!(
    RandomAccessIterator,
    Ptr<T>,
    CppIterator,
    CppInputIterator,
    CppBidirectionalIterator,
    CppRandomAccessIterator,
    EqualityComparable,
    TotallyOrdered,
    Ptr::null()
);

impl<T> RandomAccessIterator<T> {
    pub fn index(&self) -> usize {
        match self {
            Self::Vec(p) => p.get_offset(),
        }
    }
}

random_access_iterator!(
    RandomAccessIteratorUnsafe,
    *mut T,
    CppIteratorUnsafe,
    CppInputIteratorUnsafe,
    CppBidirectionalIteratorUnsafe,
    CppRandomAccessIteratorUnsafe,
    EqualityComparableUnsafe,
    TotallyOrderedUnsafe,
    std::ptr::null_mut()
);

crate::constructor::impl_trivial_copy_move!(
    <T> BidirectionalIterator<T>, <T> RandomAccessIterator<T>,
    <T> BidirectionalIteratorUnsafe<T>, <T> RandomAccessIteratorUnsafe<T>,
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

impl<T> crate::Cpp17EqualityComparableUnsafe for RandomAccessIteratorUnsafe<T> {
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

impl<T> crate::NotEqualComparableUnsafe for RandomAccessIteratorUnsafe<T> {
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

impl<T> LessThanComparableUnsafe for RandomAccessIteratorUnsafe<T> {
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

impl<T> GreaterThanComparableUnsafe for RandomAccessIteratorUnsafe<T> {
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

impl<T> LessEqualComparableUnsafe for RandomAccessIteratorUnsafe<T> {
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

impl<T> GreaterEqualComparableUnsafe for RandomAccessIteratorUnsafe<T> {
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

macro_rules! iter_step {
    ($name:ty) => {
        impl<T> IterStep for $name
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
                CppIterator::<T>::iter_post_inc(&mut *cur.borrow_mut())
            }
        }
    };
}

macro_rules! iter_step_unsafe {
    ($name:ty) => {
        impl<T> IterStep for $name
        where
            $name: CppIteratorUnsafe<T> + EqualityComparableUnsafe,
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
                CppIteratorUnsafe::<T>::iter_post_inc(cur)
            }
        }
    };
}

iter_step!(Ptr<T>);
iter_step_unsafe!(*mut T);
iter_step_unsafe!(*const T);
iter_step!(InputIterator<T>);
iter_step!(ForwardIterator<T>);
iter_step_unsafe!(InputIteratorUnsafe<T>);
iter_step_unsafe!(ForwardIteratorUnsafe<T>);
iter_step!(BidirectionalIterator<T>);
iter_step_unsafe!(BidirectionalIteratorUnsafe<T>);
iter_step!(RandomAccessIterator<T>);
iter_step_unsafe!(RandomAccessIteratorUnsafe<T>);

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
    type Iter = RandomAccessIteratorUnsafe<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.as_ptr().cast_mut())
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.as_ptr().wrapping_add(self.len()).cast_mut())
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
