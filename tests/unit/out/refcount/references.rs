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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(16)]
    pub p: Pair,
}
thread_local!(
    pub static calls_0: Value<i32> = {
        let __static = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(calls_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn make_pair_1() -> Pair {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return Pair {
        x: 1,
        y: 2,
        arr: Box::new([3, 4]),
    };
}
pub fn make_nested_2() -> Nested {
    return Nested {
        p: ({ make_pair_1() }),
    };
}
pub fn note_3(mut v: i32) {
    calls_0.with(|rc| *rc.borrow_mut() += v);
}
pub fn extended_temporaries_4(mut c: bool, mut v: i32) {
    temporary!(__tmp_0: Value<Pair >);
    let field: Ptr<i32> = field_ptr!(
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new(({ make_pair_1() }))));
            __tmp_0.as_pointer()
        },
        y
    );
    temporary!(__tmp_1: Value<Nested >);
    let nested: Ptr<i32> = field_ptr!(
        field_ptr!(
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(({ make_nested_2() }))));
                __tmp_1.as_pointer()
            },
            p
        ),
        x
    );
    temporary!(__tmp_2: Value<Pair >);
    let element: Ptr<i32> = array_field_ptr!(
        {
            temporary!(__tmp_2 = Rc::new(RefCell::new(({ make_pair_1() }))));
            __tmp_2.as_pointer()
        },
        arr
    )
    .offset((1) as isize);
    temporary!(__tmp_3: Value<i32 >);
    let chosen: Ptr<i32> = {
        temporary!(__tmp_4: Pair );
        {
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(if c {
                    {
                        (*{
                            temporary!(__tmp_4 = ({ make_pair_1() }));
                            &mut __tmp_4
                        })
                        .x
                    }
                } else {
                    v
                }))
            );
            __tmp_3.as_pointer()
        }
    };
    temporary!(__tmp_5: Value<Pair >);
    let comma: Ptr<i32> = {
        ({ note_3(10) });
        field_ptr!(
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(({ make_pair_1() }))));
                __tmp_5.as_pointer()
            },
            x
        )
    };
    temporary!(__tmp_6: Value<Pair >);
    let rvalue: Ptr<i32> = field_ptr!(
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new(({ make_pair_1() }))));
            __tmp_6.as_pointer()
        },
        y
    );
    assert!(((field.read()) == 2));
    assert!(((nested.read()) == 1));
    assert!(((element.read()) == 4));
    assert!(((chosen.read()) == 1));
    assert!(((comma.read()) == 1));
    assert!(((rvalue.read()) == 2));
    assert!(((once_5.with(Ptr::clone).read()) == 3));
    assert!((calls_0.with(|rc| *rc.borrow()) == 18));
}
thread_local!(
    static __tmp_7: Value<Pair> = {
        let __static = Rc::new(RefCell::new(({ make_pair_1() })));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(__tmp_7.with(Value::clone).as_pointer())
        });
        __static
    };
    static once_5: Ptr<i32> =
        array_field_ptr!(__tmp_7.with(Value::as_pointer), arr).offset((0) as isize);
);
thread_local!(
    static __tmp_8: Value<Pair> = {
        let __static = Rc::new(RefCell::new(({ make_pair_1() })));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(__tmp_8.with(Value::clone).as_pointer())
        });
        __static
    };
    pub static global_field_6: Ptr<i32> = field_ptr!(__tmp_8.with(Value::as_pointer), x);
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let r: Ptr<i32> = x.as_pointer();
    r.write(5);
    assert!(({ ((*x.borrow()) == 5) }));
    ({ extended_temporaries_4(true, 7) });
    assert!(((global_field_6.with(Ptr::clone).read()) == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = global_field_6.with(|_| ());
}
