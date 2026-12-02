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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct Text {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Vec<i8>>,
}
pub fn receiver_0(s: Ptr<Vec<i8>>, calls: Ptr<i32>) -> Ptr<Vec<i8>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return (s).clone();
}
pub fn temporary_1(calls: Ptr<i32>) -> Vec<i8> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(
        match (({ receiver_0(s.as_pointer(), calls.as_pointer()) }), {
            ((*calls.borrow()) as usize)
        }) {
            (__tmp_0, mut __tmp_1) => __tmp_0.with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [__tmp_1..::std::cmp::min(__tmp_1 + 2_usize, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }),
        },
    ));
    printf!(b"receiver: %s %d\n", out.decay(), (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    match (Rc::new(RefCell::new(
        Rc::new(RefCell::new(({ temporary_1(calls.as_pointer()) })))
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + 2_usize, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }),
    ))
    .as_pointer(),)
    {
        (__tmp_2,) => {
            (*out.borrow_mut()) = __tmp_2.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"temporary: %s %d\n", out.decay(), (*calls.borrow()));
    match (Rc::new(RefCell::new({
        let mut __tmp_4 = {
            ({
                (*s.borrow_mut())[0_usize] = ('j' as i8);
                0
            } as usize)
        };
        s.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [__tmp_4..::std::cmp::min(__tmp_4 + 2_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    }))
    .as_pointer(),)
    {
        (__tmp_3,) => {
            (*out.borrow_mut()) = __tmp_3.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"position mutation: %s %s\n", out.decay(), s.decay());
    match (Rc::new(RefCell::new({
        let mut __tmp_6 = {
            ({
                (*s.borrow_mut())[1_usize] = ('a' as i8);
                2
            } as usize)
        };
        s.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [0_usize..::std::cmp::min(0_usize + __tmp_6, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    }))
    .as_pointer(),)
    {
        (__tmp_5,) => {
            (*out.borrow_mut()) = __tmp_5.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"count mutation: %s %s\n", out.decay(), s.decay());
    (*out.borrow_mut())[0_usize] = ('X' as i8);
    (*s.borrow_mut())[1_usize] = ('b' as i8);
    printf!(b"independent: %s %s\n", out.decay(), s.decay());
    let mut p: Ptr<Vec<i8>> = (s.as_pointer());
    match (Rc::new(RefCell::new(p.with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[1_usize..::std::cmp::min(1_usize + 2_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    })))
    .as_pointer(),)
    {
        (__tmp_7,) => {
            (*out.borrow_mut()) = __tmp_7.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"pointer: %s\n", out.decay());
    match (Rc::new(RefCell::new(
        Rc::new(RefCell::new(
            Rc::new(RefCell::new({
                let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + 3_usize, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }),
        ))
        .as_pointer()
        .with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [1_usize..::std::cmp::min(1_usize + 1_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        }),
    ))
    .as_pointer(),)
    {
        (__tmp_8,) => {
            (*out.borrow_mut()) = __tmp_8.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"nested: %s\n", out.decay());
    match (Rc::new(RefCell::new({
        let mut __tmp_10 = { ((*s.borrow()).len() - 1) };
        s.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [__tmp_10..::std::cmp::min(__tmp_10 + 0_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    }))
    .as_pointer(),)
    {
        (__tmp_9,) => {
            (*out.borrow_mut()) = __tmp_9.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"empty: %zu\n", ((*out.borrow()).len() - 1));
    let field: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let text: Value<Text> = Rc::new(RefCell::new(Text {
        value: field.as_pointer(),
    }));
    match (
        Rc::new(RefCell::new({ (*text.borrow()).value.clone() }.with(
            |__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + 2_usize, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            },
        )))
        .as_pointer(),
    ) {
        (__tmp_11,) => {
            (*out.borrow_mut()) = __tmp_11.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(
        b"field: %s %s\n",
        out.decay(),
        { (*text.borrow()).value.clone() }.decay()
    );
    let strings: Value<Vec<Vec<i8>>> = Rc::new(RefCell::new(Vec::from([
        {
            let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        {
            let mut __bytes = Ptr::<i8>::from_string_literal(b"world").to_c_bytes();
            __bytes.push(0);
            __bytes
        },
    ])));
    let mut index: usize = 0_usize;
    match (Rc::new(RefCell::new(
        strings
            .decay()
            .offset(index.postfix_inc())
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + 2_usize, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }),
    ))
    .as_pointer(),)
    {
        (__tmp_12,) => {
            (*out.borrow_mut()) = __tmp_12.with_mut(|__v| std::mem::replace(__v, vec![0]));
        }
    };
    printf!(b"element: %s %zu\n", out.decay(), index);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
