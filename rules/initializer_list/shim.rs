// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, Const, Constructor, ConstructorUnsafe, CopyAssignable, CopyAssignableUnsafe,
    Destructible, DestructibleUnsafe, LvalueRef, LvalueRefUnsafe, MoveAssignable,
    MoveAssignableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, ZeroInitialization,
    ZeroInitializationUnsafe,
};

// std::initializer_list<T> in the refcount model: a view of an array of
// constant elements, which its copies share ([support.initlist]/1).
pub struct CxxInitializerList<T: ByteRepr> {
    elems: Ptr<T>,
    len: usize,
}

impl<T: ByteRepr> CxxInitializerList<T> {
    pub fn new(elems: Ptr<T>, len: usize) -> Self {
        Self { elems, len }
    }

    fn empty() -> Self {
        Self::new(Ptr::null(), 0)
    }

    pub fn size(self: LvalueRef<Const<Self>>) -> usize
    where
        T: ByteRepr,
    {
        self.as_pointer().with(|l| l.len)
    }

    pub fn begin(self: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: ByteRepr,
    {
        self.as_pointer().with(|l| l.elems.clone())
    }

    pub fn end(self: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: ByteRepr,
    {
        self.as_pointer().with(|l| l.elems.offset(l.len))
    }

    fn shared(self: LvalueRef<Const<Self>>) -> Self
    where
        T: ByteRepr,
    {
        self.as_pointer().with(Self::clone)
    }
}

impl<T: ByteRepr> ZeroInitialization for CxxInitializerList<T> {
    fn zero_init() -> Self {
        Self::empty()
    }
}

impl<T: ByteRepr> ByteRepr for CxxInitializerList<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T: ByteRepr> Clone for CxxInitializerList<T> {
    fn clone(&self) -> Self {
        Self::new(self.elems.clone(), self.len)
    }
}

impl<T: ByteRepr> Destructible for CxxInitializerList<T> {
    fn destroy(self: LvalueRef<Self>) {}
}

impl<T: ByteRepr> Constructor<()> for CxxInitializerList<T> {
    fn construct(self: Ptr<Self>, _: ()) {
        self.write(Self::empty());
    }
}

impl<T: ByteRepr> Constructor<(LvalueRef<Const<Self>>,)> for CxxInitializerList<T> {
    fn construct(self: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        self.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: ByteRepr> Constructor<(RvalueRef<Self>,)> for CxxInitializerList<T> {
    fn construct(self: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        self.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: ByteRepr> CopyAssignable for CxxInitializerList<T> {
    fn copy_assign(self: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        self.as_pointer()
            .write(Self::shared(LvalueRef::bind(src.as_pointer())));
        self
    }
}

impl<T: ByteRepr> MoveAssignable for CxxInitializerList<T> {
    fn move_assign(self: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        self.as_pointer()
            .write(Self::shared(LvalueRef::bind(src.as_pointer())));
        self
    }
}

// std::initializer_list<T> in the unsafe model.
pub struct CxxInitializerListUnsafe<T> {
    elems: *const T,
    len: usize,
}

impl<T> CxxInitializerListUnsafe<T> {
    pub fn new(elems: *const T, len: usize) -> Self {
        Self { elems, len }
    }

    fn empty() -> Self {
        Self {
            elems: std::ptr::null(),
            len: 0,
        }
    }

    /// # Safety
    /// `self` points to a live list.
    pub unsafe fn size(self: LvalueRefUnsafe<Const<Self>>) -> usize {
        unsafe { (*self.as_const_ptr()).len }
    }

    /// # Safety
    /// `self` points to a live list.
    pub unsafe fn begin(self: LvalueRefUnsafe<Const<Self>>) -> *const T {
        unsafe { (*self.as_const_ptr()).elems }
    }

    /// # Safety
    /// `self` points to a live list.
    pub unsafe fn end(self: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let list = unsafe { &*self.as_const_ptr() };
        list.elems.wrapping_add(list.len)
    }
}

impl<T> ZeroInitializationUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::empty()
    }
}

impl<T: 'static> ByteRepr for CxxInitializerListUnsafe<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T> Clone for CxxInitializerListUnsafe<T> {
    fn clone(&self) -> Self {
        Self {
            elems: self.elems,
            len: self.len,
        }
    }
}

impl<T> DestructibleUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn destroy(self: LvalueRefUnsafe<Self>) {}
}

impl<T> ConstructorUnsafe<()> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(self: *mut Self, _: ()) {
        unsafe { self.write(Self::empty()) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(self: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { self.write((*src.as_const_ptr()).clone()) }
    }
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(self: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { self.write((*src.as_ptr()).clone()) }
    }
}

impl<T> CopyAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn copy_assign(
        self: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { self.as_ptr().write((*src.as_const_ptr()).clone()) };
        self
    }
}

impl<T> MoveAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn move_assign(
        self: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { self.as_ptr().write((*src.as_ptr()).clone()) };
        self
    }
}
