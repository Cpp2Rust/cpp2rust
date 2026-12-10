// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::TypeId;
use std::ffi::c_void;

use crate::overload::Table;
use crate::{AnyPtr, ByteRepr, Conversions, ConversionsUnsafe, Ptr};

impl<T: Conversions + crate::ZeroInitialization> Conversions for Vec<T>
where
    Vec<T>: ByteRepr,
{
    fn table() -> Table<AnyPtr> {
        Table {
            id: TypeId::of::<Vec<T>>(),
            name: "Vec",
            arithmetic: None,
            storage: || Ptr::alloc(Vec::<T>::new()).to_any(),
            release: |ptr| ptr.downcast::<Vec<T>>().delete(),
            copy: |dst, src| {
                let (dst, src) = (dst.downcast::<Vec<T>>(), src.downcast::<Vec<T>>());
                let len = src.with(|elems| elems.len());
                dst.with_mut(|elems| *elems = (0..len).map(|_| T::zero_init()).collect());
                let element = T::table();
                for i in 0..len {
                    (element.copy)(
                        dst.decay().offset(i).to_any(),
                        src.decay().offset(i).to_any(),
                    );
                }
            },
            move_from: |dst, src| {
                let value = src.downcast::<Vec<T>>().with_mut(std::mem::take);
                dst.downcast::<Vec<T>>().with_mut(|elems| *elems = value);
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

impl<T: ConversionsUnsafe + crate::ZeroInitializationUnsafe> ConversionsUnsafe for Vec<T> {
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<Vec<T>>(),
            name: "Vec",
            arithmetic: None,
            storage: || Box::into_raw(Box::<Vec<T>>::default()).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<Vec<T>>()) }),
            copy: |dst, src| unsafe {
                let (dst, src) = (dst.cast::<Vec<T>>(), src.cast::<Vec<T>>());
                let len = (*src).len();
                dst.write((0..len).map(|_| T::zero_init()).collect());
                let element = T::table();
                for i in 0..len {
                    (element.copy)(
                        (*dst).as_mut_ptr().add(i).cast(),
                        (*src).as_mut_ptr().add(i).cast(),
                    );
                }
            },
            move_from: |dst, src| unsafe {
                dst.cast::<Vec<T>>()
                    .write(std::mem::take(&mut *src.cast::<Vec<T>>()))
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}
