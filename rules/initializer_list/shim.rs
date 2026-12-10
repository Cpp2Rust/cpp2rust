// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::TypeId;
use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;

use crate::overload::Table;
use crate::{
    AnyPtr, ByteRepr, Const, Constructor, ConstructorUnsafe, Conversions, ConversionsUnsafe,
    CopyAssignable, CopyAssignableUnsafe, Decay, Destructible, DestructibleUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, Value,
    ZeroInitialization, ZeroInitializationUnsafe,
};

// std::initializer_list<T> in the refcount model: a view of an array of
// constant elements, which its copies share ([support.initlist]/1).
pub struct CxxInitializerList<T> {
    elems: Value<Box<[T]>>,
}

impl<T> CxxInitializerList<T> {
    pub fn new<const N: usize>(elems: [T; N]) -> Self {
        Self {
            elems: Rc::new(RefCell::new(Box::new(elems) as Box<[T]>)),
        }
    }

    pub fn size(this: LvalueRef<Const<Self>>) -> usize
    where
        T: 'static,
    {
        this.as_pointer().with(|l| l.elems.borrow().len())
    }

    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: 'static,
    {
        this.as_pointer().with(|l| l.elems.decay())
    }

    fn shared(this: LvalueRef<Const<Self>>) -> Value<Box<[T]>>
    where
        T: 'static,
    {
        this.as_pointer().with(|l| l.elems.clone())
    }
}

impl<T> ZeroInitialization for CxxInitializerList<T> {
    fn zero_init() -> Self {
        Self::new([])
    }
}

impl<T: 'static> ByteRepr for CxxInitializerList<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T> Clone for CxxInitializerList<T> {
    fn clone(&self) -> Self {
        Self {
            elems: self.elems.clone(),
        }
    }
}

impl<T> Destructible for CxxInitializerList<T> {
    fn destroy(_this: Ptr<Self>) {}
}

impl<T: 'static> Constructor<()> for CxxInitializerList<T> {
    fn constructor(this: Ptr<Self>, _: ()) {
        this.write(Self::new([]));
    }
}

impl<T: 'static> Constructor<(LvalueRef<Const<Self>>,)> for CxxInitializerList<T> {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        let elems = Self::shared(LvalueRef::bind(src.as_pointer()));
        this.write(Self { elems });
    }
}

impl<T: 'static> Constructor<(RvalueRef<Self>,)> for CxxInitializerList<T> {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let elems = Self::shared(LvalueRef::bind(src.as_pointer()));
        this.write(Self { elems });
    }
}

impl<T: 'static> CopyAssignable for CxxInitializerList<T> {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        let elems = Self::shared(LvalueRef::bind(src.as_pointer()));
        this.write(Self { elems });
        this
    }
}

impl<T: 'static> MoveAssignable for CxxInitializerList<T> {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        let elems = Self::shared(LvalueRef::bind(src.as_pointer()));
        this.write(Self { elems });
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
                let elems = Self::shared(LvalueRef::bind(src.downcast::<Self>()));
                dst.downcast::<Self>().write(Self { elems });
            },
            move_from: |dst, src| {
                let elems = Self::shared(LvalueRef::bind(src.downcast::<Self>()));
                dst.downcast::<Self>().write(Self { elems });
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

// std::initializer_list<T> in the unsafe model.
pub struct CxxInitializerListUnsafe<T> {
    elems: Rc<[T]>,
}

impl<T> CxxInitializerListUnsafe<T> {
    pub fn new<const N: usize>(elems: [T; N]) -> Self {
        Self {
            elems: Rc::from(elems),
        }
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let elems = unsafe { &(*this.as_const_ptr()).elems };
        elems.len()
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn begin(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let elems = unsafe { &(*this.as_const_ptr()).elems };
        elems.as_ptr()
    }
}

impl<T> ZeroInitializationUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::new([])
    }
}

impl<T: 'static> ByteRepr for CxxInitializerListUnsafe<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T> Clone for CxxInitializerListUnsafe<T> {
    fn clone(&self) -> Self {
        Self {
            elems: self.elems.clone(),
        }
    }
}

impl<T> DestructibleUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn destroy(_this: *mut Self) {}
}

impl<T> ConstructorUnsafe<()> for CxxInitializerListUnsafe<T> {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { (*this).elems = Rc::from([]) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { (*this).elems = (*src.as_const_ptr()).elems.clone() }
    }
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { (*this).elems = (*src.as_ptr()).elems.clone() }
    }
}

impl<T> CopyAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        unsafe { (*this).elems = (*src.as_const_ptr()).elems.clone() };
        this
    }
}

impl<T> MoveAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        unsafe { (*this).elems = (*src.as_ptr()).elems.clone() };
        this
    }
}

impl<T: 'static> ConversionsUnsafe for CxxInitializerListUnsafe<T> {
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<Self>(),
            name: "CxxInitializerListUnsafe",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(Self::new([]))).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<Self>()) }),
            copy: |dst, src| unsafe {
                (*dst.cast::<Self>()).elems = (*src.cast::<Self>()).elems.clone();
            },
            move_from: |dst, src| unsafe {
                (*dst.cast::<Self>()).elems = (*src.cast::<Self>()).elems.clone();
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}
