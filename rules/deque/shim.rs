// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    AsPointer, ByteRepr, Cpp17EmplaceConstructible, Cpp17EmplaceConstructibleUnsafe, LvalueRef,
    LvalueRefUnsafe, Ptr, Value, ZeroInitialization, ZeroInitializationUnsafe,
};

// [sequence.reqmts]: emplace_back(args) appends an object constructed from
// args, and returns a pointer to it.
pub fn deque_emplace_back<T, A, I, Args>(this: LvalueRef<Vec<T>>, args: Args) -> Ptr<T>
where
    T: Cpp17EmplaceConstructible<A, Args, I> + ZeroInitialization,
    A: ByteRepr + ZeroInitialization,
{
    let this = this.as_pointer();
    let alloc: Value<A> = Rc::new(RefCell::new(A::zero_init()));
    let n = this.with_mut(|elems: &mut Vec<T>| {
        elems.push(T::zero_init());
        elems.len() - 1
    });
    let p = this.decay().offset(n);
    <T as Cpp17EmplaceConstructible<A, Args, I>>::emplace_construct(
        LvalueRef::bind(alloc.as_pointer()),
        p.clone(),
        args,
    );
    p
}

/// # Safety
/// `args` refer to live objects.
pub unsafe fn deque_emplace_back_unsafe<T, A, I, Args>(this: &mut Vec<T>, args: Args) -> &mut T
where
    T: Cpp17EmplaceConstructibleUnsafe<A, Args, I> + ZeroInitializationUnsafe,
    A: ZeroInitializationUnsafe,
{
    unsafe {
        let mut alloc = A::zero_init();
        let mut value = T::zero_init();
        <T as Cpp17EmplaceConstructibleUnsafe<A, Args, I>>::emplace_construct(
            LvalueRefUnsafe::bind(&raw mut alloc),
            &raw mut value,
            args,
        );
        this.push_mut(value)
    }
}
