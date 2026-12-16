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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
operators!(
    S,
    comma = |__lhs, __rhs| -> S {
        ({
            operator_comma_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_comma_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ (a.with(|__s| __s.v) * 10) } + { b.with(|__s| __s.v) }),
    };
}
pub fn operator_literal__k_1(mut v: u64) -> i64 {
    return (((v).wrapping_mul(1000_u64)) as i64);
}
pub fn operator_literal__half_2(mut v: f64) -> f64 {
    return (v / 2_f64);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 3 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!(
        ({
            ({
                operator_comma_0(
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(t.as_pointer()),
                )
            })
            .v
        } == 34)
    );
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(
                            ({
                                operator_comma_0(
                                    LvalueRef::bind(s.as_pointer()),
                                    LvalueRef::bind(t.as_pointer()),
                                )
                            })
                        ))
                    );
                    operator_comma_0(
                        LvalueRef::bind(__tmp_0.as_pointer()),
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
                .v
            } == 343)
        )
    };
    assert!((({ operator_literal__k_1(2_u64,) }) == 2000_i64));
    assert!((({ operator_literal__half_2(3_f64,) }) == 1.5_f64));
    assert!((({ operator_literal__k_1(4_u64,) }) == 4000_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
