extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, Pointer<Const<i8 >>)]
#[byte_size(32)]
pub struct p4_pointer_into_argument_temporary_Text {
    #[offset(0)]
    #[byte_size(32)]
    pub chars: Vec<i8>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub fn constructor_1(this: Ptr<Self>, chars: Pointer<Const<i8>>) {
        let mut chars = chars.as_pointer();
        field!(this, chars).write({
            let mut __bytes = chars.to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn data(this: Ptr<Self>) -> Ptr<i8> {
        return field_ref!(this, chars).decay();
    }
}
pub fn data_of_0(text: Ptr<p4_pointer_into_argument_temporary_Text>) -> Ptr<i8> {
    return ({ p4_pointer_into_argument_temporary_Text::data((text).clone()) });
}
pub fn make_1(__return: Ptr<p4_pointer_into_argument_temporary_Text>) {
    p4_pointer_into_argument_temporary_Text::constructor_1(
        __return.clone(),
        Pointer::bind(Ptr::<i8>::from_string_literal(b"hello")),
    );
    return;
}
pub fn test_2() {
    let mut first: i8 = (({
        let _text: Value<p4_pointer_into_argument_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ make_1(_text.as_pointer()) });
        data_of_0(_text.as_pointer())
    })
    .read());
    assert!(((first as i32) == (('h' as i8) as i32)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
