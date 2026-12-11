// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::TypeId;
use std::ffi::c_void;

use crate::overload::Table;
use crate::{
    AnyPtr, ByteRepr, Const, Constructor, ConstructorUnsafe, Conversions, ConversionsUnsafe,
    CopyAssignable, CopyAssignableUnsafe, Destructible, DestructibleUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe,
    ZeroInitialization, ZeroInitializationUnsafe,
};

// std::initializer_list<T> in the refcount model: a view of an array of
// constant elements, which its copies share ([support.initlist]/1).
pub struct CxxInitializerList<T> {
    elems: Ptr<T>,
    len: usize,
}

impl<T> CxxInitializerList<T> {
    pub fn new(elems: Ptr<T>, len: usize) -> Self {
        Self { elems, len }
    }

    fn empty() -> Self {
        Self::new(Ptr::null(), 0)
    }

    pub fn size(this: LvalueRef<Const<Self>>) -> usize
    where
        T: 'static,
    {
        this.as_pointer().with(|l| l.len)
    }

    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: 'static,
    {
        this.as_pointer().with(|l| l.elems.clone())
    }

    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: 'static,
    {
        this.as_pointer().with(|l| l.elems.offset(l.len))
    }

    fn shared(this: LvalueRef<Const<Self>>) -> Self
    where
        T: 'static,
    {
        this.as_pointer().with(Self::clone)
    }
}

impl<T> ZeroInitialization for CxxInitializerList<T> {
    fn zero_init() -> Self {
        Self::empty()
    }
}

impl<T: 'static> ByteRepr for CxxInitializerList<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T> Clone for CxxInitializerList<T> {
    fn clone(&self) -> Self {
        Self::new(self.elems.clone(), self.len)
    }
}

impl<T> Destructible for CxxInitializerList<T> {
    fn destroy(_this: Ptr<Self>) {}
}

impl<T: 'static> Constructor<()> for CxxInitializerList<T> {
    fn constructor(this: Ptr<Self>, _: ()) {
        this.write(Self::empty());
    }
}

impl<T: 'static> Constructor<(LvalueRef<Const<Self>>,)> for CxxInitializerList<T> {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: 'static> Constructor<(RvalueRef<Self>,)> for CxxInitializerList<T> {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: 'static> CopyAssignable for CxxInitializerList<T> {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
        this
    }
}

impl<T: 'static> MoveAssignable for CxxInitializerList<T> {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
        this
    }
}

impl<T: 'static> Conversions for CxxInitializerList<T> {
    fn table() -> Table<AnyPtr> {
        Table {
            id: TypeId::of::<Self>(),
            name: "CxxInitializerList",
            arithmetic: None,
            storage: || Ptr::alloc(Self::zero_init()).to_any(),
            release: |ptr| ptr.downcast::<Self>().delete(),
            copy: |dst, src| {
                dst.downcast::<Self>()
                    .write(Self::shared(LvalueRef::bind(src.downcast::<Self>())));
            },
            move_from: |dst, src| {
                dst.downcast::<Self>()
                    .write(Self::shared(LvalueRef::bind(src.downcast::<Self>())));
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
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
    /// `this` points to a live list.
    pub unsafe fn size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        unsafe { (*this.as_const_ptr()).len }
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn begin(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        unsafe { (*this.as_const_ptr()).elems }
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn end(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let list = unsafe { &*this.as_const_ptr() };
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
    unsafe fn destroy(_this: *mut Self) {}
}

impl<T> ConstructorUnsafe<()> for CxxInitializerListUnsafe<T> {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { this.write(Self::empty()) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { this.write((*src.as_const_ptr()).clone()) }
    }
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { this.write((*src.as_ptr()).clone()) }
    }
}

impl<T> CopyAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        unsafe { this.write((*src.as_const_ptr()).clone()) };
        this
    }
}

impl<T> MoveAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        unsafe { this.write((*src.as_ptr()).clone()) };
        this
    }
}

impl<T: 'static> ConversionsUnsafe for CxxInitializerListUnsafe<T> {
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<Self>(),
            name: "CxxInitializerListUnsafe",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(Self::empty())).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<Self>()) }),
            copy: |dst, src| unsafe {
                dst.cast::<Self>().write((*src.cast::<Self>()).clone());
            },
            move_from: |dst, src| unsafe {
                dst.cast::<Self>().write((*src.cast::<Self>()).clone());
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}
