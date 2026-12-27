// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::{ByteRepr, Const, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe, Volatile};

fn lvalue_reference_drops_const(r: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
    r.into()
}

fn lvalue_reference_drops_volatile(r: LvalueRef<Volatile<i32>>) -> LvalueRef<i32> {
    r.into()
}

fn lvalue_reference_drops_one_of_two(r: LvalueRef<Const<Volatile<i32>>>) -> LvalueRef<Const<i32>> {
    r.into()
}

fn rvalue_reference_drops_const(r: RvalueRef<Const<i32>>) -> RvalueRef<i32> {
    r.into()
}

fn rvalue_reference_binds_to_lvalue(r: LvalueRef<i32>) -> RvalueRef<i32> {
    r.into()
}

fn lvalue_reference_binds_to_rvalue(r: RvalueRef<i32>) -> LvalueRef<i32> {
    r.into()
}

fn volatile_lvalue_reference_binds_to_rvalue(
    r: RvalueRef<i32>,
) -> LvalueRef<Const<Volatile<i32>>> {
    r.into()
}

fn unsafe_lvalue_reference_drops_const(r: LvalueRefUnsafe<Const<i32>>) -> LvalueRefUnsafe<i32> {
    r.into()
}

fn unsafe_rvalue_reference_binds_to_lvalue(r: LvalueRefUnsafe<i32>) -> RvalueRefUnsafe<i32> {
    r.into()
}

fn unsafe_lvalue_reference_binds_to_rvalue(r: RvalueRefUnsafe<i32>) -> LvalueRefUnsafe<i32> {
    r.into()
}

fn writes_through_const_reference(r: LvalueRef<Const<i32>>) {
    r.as_pointer().write(1);
}

fn moves_from_const_reference<T: ByteRepr>(r: LvalueRef<Const<T>>) -> RvalueRef<T> {
    RvalueRef::bind(r.as_pointer())
}

fn unsafe_moves_from_const_reference(r: LvalueRefUnsafe<Const<i32>>) -> RvalueRefUnsafe<i32> {
    RvalueRefUnsafe::bind(r.as_const_ptr())
}

fn main() {}
