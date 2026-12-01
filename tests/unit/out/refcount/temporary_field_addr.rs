extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    CopyAssignable,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    CopyAssignable,
    Swappable,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(56)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
    #[offset(48)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
}
impl Default for Outer {
    fn default() -> Self {
        {
            Outer {
                values: Default::default(),
                inner: <Inner>::default(),
                name: (0..8).map(|_| 0_i8).collect::<Box<[i8]>>(),
            }
        }
    }
}
pub fn make_0(this: Ptr<Outer>, calls: Ptr<i32>) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    this.write(Outer {
        values: Vec::from([1, 2, 3]),
        inner: Inner {
            values: Vec::from([4, 5, 6]),
        },
        name: i8::array_from_literal(b"abc\0\0\0\0\0"),
    });
    return;
}
pub fn sum_1(values: Ptr<Vec<i32>>) -> i32 {
    let mut total: i32 = 0;
    'loop_: for value in IterRange::new(values.decay().begin(), values.decay().end()) {
        let mut value: i32 = (value.iter_deref().read());
        total += value;
    }
    return total;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let mut member: i32 = ({
        sum_1(
            (match Rc::new(RefCell::new({
                let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
                ({ make_0(Ptr::clone(&__v.as_pointer()), calls.as_pointer()) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }))
            .as_pointer()
            {
                __tmp_0 => field_ref!(__tmp_0, values).as_pointer(),
            }),
        )
    });
    let mut nested: i32 = ({
        sum_1(
            (match Rc::new(RefCell::new({
                let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
                ({ make_0(Ptr::clone(&__v.as_pointer()), calls.as_pointer()) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }))
            .as_pointer()
            {
                __tmp_1 => field_ref!(field_ptr!(__tmp_1, inner), values).as_pointer(),
            }),
        )
    });
    let mut element: i32 = (match (
        (match Rc::new(RefCell::new({
            let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
            ({ make_0(Ptr::clone(&__v.as_pointer()), calls.as_pointer()) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))
        .as_pointer()
        {
            __tmp_3 => field_ref!(__tmp_3, values).as_pointer(),
        }),
        { (((*calls.borrow()) - 2) as usize) },
    ) {
        (__tmp_2, mut __tmp_4) => {
            if __tmp_4 >= (*__tmp_2.upgrade().deref()).len() {
                panic!("out of bounds access")
            }
            __tmp_2.decay().offset((__tmp_4) as isize)
        }
    }
    .read());
    let mut length: usize = (match Rc::new(RefCell::new({
        let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
        ({ make_0(Ptr::clone(&__v.as_pointer()), calls.as_pointer()) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }))
    .as_pointer()
    {
        __tmp_5 => array_field_ptr!(__tmp_5, name),
    })
    .to_c_string_iterator()
    .count();
    let mut aggregate: i32 = ({
        sum_1(
            (match Rc::new(RefCell::new(Outer {
                values: Vec::from([7]),
                inner: Inner {
                    values: Vec::from([8, 9]),
                },
                name: i8::array_from_literal(b"x\0\0\0\0\0\0\0"),
            }))
            .as_pointer()
            {
                __tmp_6 => field_ref!(field_ptr!(__tmp_6, inner), values).as_pointer(),
            }),
        )
    });
    printf!(
        b"%d %d %d %zu %d %d\n",
        member,
        nested,
        element,
        length,
        aggregate,
        (*calls.borrow())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
