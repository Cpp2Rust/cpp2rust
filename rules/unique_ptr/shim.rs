// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::TypeId;
use std::ffi::c_void;

use crate::overload::Table;
use crate::{
    AnyPtr, ByteRepr, Constructor, ConstructorUnsafe, Conversions, ConversionsUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe,
    Swappable, SwappableUnsafe, Value,
};

pub trait CppArray<T> {}

impl<T> crate::IsNothrowMoveConstructible for Option<Value<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Value<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<[T]>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<[T]>> {
    type Type = crate::FalseType;
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T> crate::Destructible for Option<Value<T>> {
    fn destroy(_this: Ptr<Self>) {}
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ?Sized> crate::DestructibleUnsafe for Option<Box<T>> {
    unsafe fn destroy(_this: *mut Self) {}
}

impl<T> Constructor<(RvalueRef<Self>,)> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
        this.clone()
    }
}

impl<T: ?Sized> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for Option<Box<T>> {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        let src = src.as_ptr();
        unsafe { *this = (*src).take() };
        this
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(Option::take));
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<T: 'static> Conversions for Option<Value<T>>
where
    Option<Value<T>>: ByteRepr,
{
    fn table() -> Table<AnyPtr> {
        type Owner<T> = Option<Value<T>>;
        Table {
            id: TypeId::of::<Owner<T>>(),
            name: "unique_ptr",
            arithmetic: None,
            storage: || Ptr::alloc(Owner::<T>::None).to_any(),
            release: |ptr| ptr.downcast::<Owner<T>>().delete(),
            copy: |_, _| panic!("unique_ptr is not copy constructible"),
            move_from: |dst, src| {
                let value = src.downcast::<Owner<T>>().with_mut(Option::take);
                dst.downcast::<Owner<T>>().with_mut(|owner| *owner = value);
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

impl<T: 'static> ConversionsUnsafe for Option<Box<T>> {
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<Option<Box<T>>>(),
            name: "unique_ptr",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(Option::<Box<T>>::None)).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<Option<Box<T>>>()) }),
            copy: |_, _| panic!("unique_ptr is not copy constructible"),
            move_from: |dst, src| unsafe {
                dst.cast::<Option<Box<T>>>()
                    .write((*src.cast::<Option<Box<T>>>()).take())
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}
