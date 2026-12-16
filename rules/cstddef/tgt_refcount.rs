// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f3<T1>(a0: LvalueRef<u8>, a1: T1) -> Ptr<u8>
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    let __a = a0.as_pointer();
    __a.write(((__a.read() as u32) << a1) as u8);
    __a
}

fn f4<T1>(a0: LvalueRef<u8>, a1: T1) -> Ptr<u8>
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    let __a = a0.as_pointer();
    __a.write(((__a.read() as u32) >> a1) as u8);
    __a
}
