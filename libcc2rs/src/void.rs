// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::rc::Rc;

use crate::rc::Ptr;
use crate::reinterpret::ByteRepr;

pub trait ErasedPtr: std::any::Any {
    fn as_bytes(&self) -> Ptr<u8>;
    // The address of the byte that the pointer points to, which is the same
    // for pointers of any type to the same object.
    fn byte_address(&self) -> usize;
    fn as_any(&self) -> &dyn std::any::Any;
    fn equals(&self, other: &dyn ErasedPtr) -> bool;
    fn is_null(&self) -> bool;
    fn to_int(&self) -> usize;
    // The address of a pointer that holds only one, which it is compared by.
    fn address_only(&self) -> Option<usize>;
    // Copies len bytes from src as whole values, if it points to the same
    // type, whose values have different sizes, e.g., the rows of a 2D array.
    fn memcpy_values(&self, _src: &dyn ErasedPtr, _len: usize) -> bool {
        false
    }
}

impl PartialEq for dyn ErasedPtr {
    fn eq(&self, other: &Self) -> bool {
        self.equals(other)
    }
}

impl<T> ErasedPtr for Ptr<T>
where
    T: ByteRepr + 'static,
    Ptr<T>: PartialEq,
{
    fn as_bytes(&self) -> Ptr<u8> {
        self.reinterpret_cast::<u8>()
    }

    fn byte_address(&self) -> usize {
        Ptr::byte_address(self)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn equals(&self, other: &dyn ErasedPtr) -> bool {
        if self.address_only().is_some() || other.address_only().is_some() {
            return self.address_only() == other.address_only();
        }
        other.byte_address() == self.byte_address()
    }

    fn is_null(&self) -> bool {
        Ptr::<T>::is_null(self)
    }

    fn to_int(&self) -> usize {
        Ptr::<T>::to_int(self)
    }

    fn address_only(&self) -> Option<usize> {
        Ptr::address_only(self)
    }

    fn memcpy_values(&self, src: &dyn ErasedPtr, len: usize) -> bool {
        if !T::VARIABLE_SIZE {
            return false;
        }
        let Some(src) = src.as_any().downcast_ref::<Ptr<T>>() else {
            return false;
        };
        let mut dst = self.clone();
        let mut src = src.clone();
        let mut copied = 0;
        while copied < len {
            let bytes = src.with(|value| {
                let mut buf = vec![0; value.value_byte_size()];
                value.to_bytes(&mut buf);
                buf
            });
            dst.with_mut(|value| value.assign_bytes(&bytes));
            copied += bytes.len();
            dst += 1;
            src += 1;
        }
        assert_eq!(copied, len, "ub: memcpy of part of an array");
        true
    }
}

#[derive(Clone)]
pub struct AnyPtr {
    pub(crate) ptr: Rc<dyn ErasedPtr>,
}

impl<T: ByteRepr + 'static> Ptr<T> {
    pub fn to_any(&self) -> AnyPtr {
        AnyPtr {
            ptr: Rc::new(self.clone()),
        }
    }
}

impl<T: ByteRepr + 'static> Ptr<crate::Const<T>> {
    pub fn to_any(&self) -> AnyPtr {
        self.cast_mut().to_any()
    }
}

impl crate::ZeroInitialization for AnyPtr {
    #[inline]
    fn zero_init() -> Self {
        AnyPtr::default()
    }
}

impl Default for AnyPtr {
    fn default() -> Self {
        Ptr::<()>::null().to_any()
    }
}

impl AnyPtr {
    pub fn reinterpret_cast<T: ByteRepr>(&self) -> Ptr<T> {
        if self.ptr.is_null() {
            return Ptr::<T>::null();
        }
        if let Some(p) = self.ptr.as_any().downcast_ref::<Ptr<T>>() {
            return p.clone();
        }
        self.ptr.as_bytes().reinterpret_cast::<T>()
    }

    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }

    pub fn downcast<T: ByteRepr>(&self) -> Ptr<T> {
        self.ptr
            .as_any()
            .downcast_ref::<Ptr<T>>()
            .unwrap_or_else(|| panic!("not a pointer to {}", std::any::type_name::<T>()))
            .clone()
    }
}

impl PartialEq for AnyPtr {
    fn eq(&self, other: &Self) -> bool {
        *self.ptr == *other.ptr
    }
}

impl AnyPtr {
    fn order_key(&self) -> (Option<usize>, usize) {
        match self.ptr.address_only() {
            Some(address) => (Some(address), 0),
            None => (None, self.ptr.byte_address()),
        }
    }
}

crate::operators!(
    AnyPtr,
    is_less = |a, b| a.with(|a| b.with(|b| a.order_key() < b.order_key())),
    is_greater = |a, b| a.with(|a| b.with(|b| a.order_key() > b.order_key())),
    is_less_equal = |a, b| a.with(|a| b.with(|b| a.order_key() <= b.order_key())),
    is_greater_equal = |a, b| a.with(|a| b.with(|b| a.order_key() >= b.order_key())),
    three_way = |a, b| -> crate::StrongOrdering {
        a.with(|a| b.with(|b| crate::StrongOrdering::from(a.order_key().cmp(&b.order_key()))))
    },
    logical_not = |a| -> bool { a.with(AnyPtr::is_null) },
);

impl crate::Cpp17EqualityComparable for AnyPtr {
    type EqualResult = bool;

    fn equal(
        __return: crate::Ptr<bool>,
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) -> bool {
        a.as_pointer()
            .with(|a| b.as_pointer().with(|b| *a.ptr == *b.ptr))
    }
}

impl crate::NotEqualComparable for AnyPtr {
    type NotEqualResult = bool;

    fn not_equal(
        __return: crate::Ptr<bool>,
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) -> bool {
        a.as_pointer()
            .with(|a| b.as_pointer().with(|b| *a.ptr != *b.ptr))
    }
}

impl std::fmt::Debug for AnyPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.ptr.as_bytes(), f)
    }
}

impl AnyPtr {
    // char buffers are Ptr<i8>; access them directly rather than through a
    // reinterpreted byte view.
    fn as_chars(&self) -> Option<&Ptr<i8>> {
        self.ptr.as_any().downcast_ref::<Ptr<i8>>()
    }

    pub fn memcpy(&self, src: &AnyPtr, len: usize) {
        if let (Some(dst), Some(src)) = (self.as_chars(), src.as_chars()) {
            return dst.memcpy(src, len);
        }
        if self.ptr.memcpy_values(&*src.ptr, len) {
            return;
        }
        let dst_u8 = self.ptr.as_bytes();
        let src_u8 = src.ptr.as_bytes();
        dst_u8.memcpy(&src_u8, len);
    }

    pub fn memset(&self, value: u8, num: usize) {
        if let Some(dst) = self.as_chars() {
            return dst.memset(value as i8, num);
        }
        self.ptr.as_bytes().memset(value, num);
    }

    pub fn memcmp(&self, other: &AnyPtr, len: usize) -> i32 {
        if let (Some(a), Some(b)) = (self.as_chars(), other.as_chars()) {
            return a.memcmp(b, len);
        }
        let a = self.ptr.as_bytes();
        let b = other.ptr.as_bytes();
        a.memcmp(&b, len)
    }
}

impl ByteRepr for AnyPtr {
    #[inline]
    fn byte_size() -> usize {
        std::mem::size_of::<usize>()
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        self.to_int().to_bytes(buf)
    }
    fn from_bytes(buf: &[u8]) -> Self {
        Self::from_int(usize::from_bytes(buf))
    }
}

// Casts between pointers and integers (see escape.rs).
impl AnyPtr {
    pub fn to_int(&self) -> usize {
        self.ptr.to_int()
    }

    // A pointer to bytes, which is cast to the type it is accessed as.
    pub fn from_int(address: usize) -> Self {
        Ptr::<u8>::from_int(address).to_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anyptr_null_cast() {
        // void* nullptr
        let any = Ptr::<()>::null().to_any();
        let p = any.reinterpret_cast::<u32>();
        assert!(p.is_null());

        let p2 = any.reinterpret_cast::<u8>();
        assert!(p2.is_null());

        // int* nullptr
        let any2 = Ptr::<i32>::null().to_any();
        let p3 = any2.reinterpret_cast::<f32>();
        assert!(p3.is_null());
    }

    #[test]
    fn anyptr_eq_across_types() {
        let p: Ptr<i32> = Ptr::alloc_array(vec![1, 2, 3].into_boxed_slice());
        let bytes = p.reinterpret_cast::<u8>();
        assert!(p.offset(1).to_any() == bytes.offset(4).to_any());
        assert!(p.offset(1).to_any() != bytes.offset(3).to_any());
        assert!(bytes.offset(8).reinterpret_cast::<u16>().to_any() == p.offset(2).to_any());
        assert!(Ptr::<i32>::null().to_any() == Ptr::<u8>::null().to_any());
        assert!(p.to_any() != Ptr::<i32>::null().to_any());
        p.delete();
    }

    #[test]
    fn to_any_without_clone() {
        let p: Ptr<std::fs::File> = Ptr::null(); // std::fs::File is not Clone
        let any = p.to_any();
        let recovered = any.reinterpret_cast::<std::fs::File>();
        assert!(recovered.is_null());
    }
}
