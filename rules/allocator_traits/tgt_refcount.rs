// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: ZeroInitialization>() -> T1 {
    ZeroInitialization::zero_init()
}

fn t2() -> usize {
    0_usize
}

fn t3() -> isize {
    0_isize
}

fn f1<T1: AllocatorTraits<SizeType = usize>>(a0: LvalueRef<Const<T1>>) -> usize {
    <T1 as AllocatorTraits>::max_size(a0)
}

fn f2<T1: AllocatorTraits>(ret: Ptr<T1>, a0: LvalueRef<Const<T1>>) {
    <T1 as AllocatorTraits>::select_on_container_copy_construction(ret, a0)
}
