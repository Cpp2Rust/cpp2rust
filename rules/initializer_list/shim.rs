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

    pub fn size(&self) -> usize {
        self.len
    }

    pub fn begin(&self) -> Ptr<T> {
        self.elems.clone()
    }

    pub fn end(&self) -> Ptr<T> {
        self.elems.offset(self.len)
    }

    fn shared(this: LvalueRef<Const<Self>>) -> Self
    where
        T: ByteRepr,
    {
        this.as_pointer().with(Self::clone)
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
    fn destroy(_this: LvalueRef<Self>) {}
}

impl<T: ByteRepr> Constructor<()> for CxxInitializerList<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self::empty());
    }
}

impl<T: ByteRepr> Constructor<(LvalueRef<Const<Self>>,)> for CxxInitializerList<T> {
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: ByteRepr> Constructor<(RvalueRef<Self>,)> for CxxInitializerList<T> {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: ByteRepr> CopyAssignable for CxxInitializerList<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        this.as_pointer()
            .write(Self::shared(LvalueRef::bind(src.as_pointer())));
        this
    }
}

impl<T: ByteRepr> MoveAssignable for CxxInitializerList<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        this.as_pointer()
            .write(Self::shared(LvalueRef::bind(src.as_pointer())));
        this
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

    pub fn size(&self) -> usize {
        self.len
    }

    pub fn begin(&self) -> *const T {
        self.elems
    }

    pub fn end(&self) -> *const T {
        self.elems.wrapping_add(self.len)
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
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<T> ConstructorUnsafe<()> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self::empty()) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { this.write((*src.as_const_ptr()).clone()) }
    }
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { this.write((*src.as_ptr()).clone()) }
    }
}

impl<T> CopyAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { this.as_ptr().write((*src.as_const_ptr()).clone()) };
        this
    }
}

impl<T> MoveAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { this.as_ptr().write((*src.as_ptr()).clone()) };
        this
    }
}
