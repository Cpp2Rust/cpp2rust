// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1>() -> CxxAllocator<T1> {
    CxxAllocator::zero_init()
}

fn f1<T1: ZeroInitialization + ByteRepr>(a0: LvalueRef<CxxAllocator<T1>>, a1: usize) -> Ptr<T1> {
    <CxxAllocator<T1> as Cpp17Allocator>::allocate(a0, a1).as_pointer()
}

fn f2<T1: ZeroInitialization + ByteRepr>(a0: LvalueRef<CxxAllocator<T1>>, a1: Ptr<T1>, a2: usize) {
    <CxxAllocator<T1> as Cpp17Allocator>::deallocate(a0, Pointer::bind(a1), a2)
}
