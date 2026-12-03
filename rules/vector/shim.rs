// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ArgRepr, ByteRepr, Const, ConstructibleFrom, ConstructibleFromUnsafe, CopyAssignable,
    CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe, FnPtrArg, LvalueRef,
    LvalueRefUnsafe, MoveConstructibleUnsafe, Ptr, RvalueRefUnsafe, ZeroInitialization,
    copy_constructed_unsafe, record_from_repr,
};

impl<T: ByteRepr> ByteRepr for Vec<T> {}

impl<T: 'static> FnPtrArg for Vec<T> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

crate::constructor::impl_move_by_take!(<T> Vec<T>);

// TODO: destroy the elements; this destructor does nothing.
impl<T> crate::Destructible for Vec<T> {
    fn destroy(_this: Ptr<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<T> crate::DestructibleUnsafe for Vec<T> {
    unsafe fn destroy(_this: *mut Self) {}
}

// A vector is copied by copying its elements, each with its copy constructor.
impl<T: CopyConstructible + ZeroInitialization + ByteRepr>
    ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Vec<T>
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(T::copied_elems(&src.as_pointer()));
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> CopyConstructible for Vec<T> {
    fn copied(src: Ptr<Self>) -> Self {
        T::copied_elems(&src)
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> CopyAssignable for Vec<T> {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        this.write(T::copied_elems(&src.as_pointer()));
        this.clone()
    }
}

// Pushes to v an element that construct constructs in place from src, which
// may point into v, and so into the storage that the push reallocates.
unsafe fn push_constructed<T>(v: &mut Vec<T>, src: *mut T, construct: impl FnOnce(*mut T, *mut T)) {
    let len = v.len();
    let size = std::mem::size_of::<T>();
    let offset = (src as usize).wrapping_sub(v.as_ptr() as usize);
    let index = (size != 0 && offset < len * size).then(|| offset / size);
    v.reserve(1);
    let src = match index {
        Some(index) => unsafe { v.as_mut_ptr().add(index) },
        None => src,
    };
    unsafe {
        construct(v.as_mut_ptr().add(len), src);
        v.set_len(len + 1);
    }
}

// The push_back of a C++ vector in the unsafe model, which constructs the
// element in place.
pub trait PushConstructedUnsafe<T> {
    /// Pushes an element that the copy constructor constructs from `src`.
    ///
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn push_copied(&mut self, src: *const T)
    where
        T: CopyConstructibleUnsafe;

    /// Pushes an element that the move constructor constructs from `src`.
    ///
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn push_moved(&mut self, src: *mut T)
    where
        T: MoveConstructibleUnsafe;
}

impl<T> PushConstructedUnsafe<T> for Vec<T> {
    unsafe fn push_copied(&mut self, src: *const T)
    where
        T: CopyConstructibleUnsafe,
    {
        unsafe {
            push_constructed(self, src.cast_mut(), |dst, src| {
                <T as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<T>>,)>>::constructor(
                    dst,
                    (LvalueRefUnsafe::bind(src),),
                )
            })
        }
    }

    unsafe fn push_moved(&mut self, src: *mut T)
    where
        T: MoveConstructibleUnsafe,
    {
        unsafe {
            push_constructed(self, src, |dst, src| {
                <T as ConstructibleFromUnsafe<(RvalueRefUnsafe<T>,)>>::constructor(
                    dst,
                    (RvalueRefUnsafe::bind(src),),
                )
            })
        }
    }
}

unsafe fn copied_elems_unsafe<T: CopyConstructibleUnsafe>(src: *const Vec<T>) -> Vec<T> {
    unsafe {
        (*src)
            .iter()
            .map(|elem| copy_constructed_unsafe(elem))
            .collect()
    }
}

impl<T: CopyConstructibleUnsafe> ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for Vec<T>
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, copied_elems_unsafe(src)) }
    }
}

impl<T: CopyConstructibleUnsafe> CopyConstructibleUnsafe for Vec<T> {}

impl<T: CopyConstructibleUnsafe> CopyAssignableUnsafe for Vec<T> {
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        let src = src.as_const_ptr();
        unsafe { *this = copied_elems_unsafe(src) };
        this
    }
}
