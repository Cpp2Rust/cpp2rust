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
impl S {
    pub fn operator_add_1(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) + a);
    }
    pub fn operator_add_2(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) + a) + 1);
    }
    pub fn operator_add_3(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) + a) + 2);
    }
    pub fn operator_sub_4(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) - a);
    }
    pub fn operator_sub_5(this: RvalueRef<Self>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) - a) - 1);
    }
    pub fn operator_mul_6(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) * a);
    }
    pub fn operator_mul_7(this: RvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) * a) * 2);
    }
    pub fn operator_index_8(this: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) + i);
    }
    pub fn operator_index_9(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) + i) + 100);
    }
}
operators!(
    S,
    i32,
    multiplication = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ S::operator_mul_6(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ S::operator_add_2(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    subscripting = |__lhs, __rhs| -> i32 {
        ({ S::operator_index_9(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
    },
);
operators!(
    S,
    i32,
    multiplication = |__return, __lhs: RvalueRef<Const<S>>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(({ S::operator_mul_7(RvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
operators!(
    S,
    i32,
    addition = |__return, __lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(({ S::operator_add_1(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
operators!(
    S,
    i32,
    addition = |__return, __lhs: LvalueRef<Volatile<S>>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(({ S::operator_add_3(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
operators!(
    S,
    i32,
    subtraction = |__return, __lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(({ S::operator_sub_4(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
operators!(
    S,
    i32,
    subtraction = |__return, __lhs: RvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(({ S::operator_sub_5(RvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
operators!(
    S,
    i32,
    subscripting = |__lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        ({ S::operator_index_8(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 10 }));
    let cs: Value<S> = Rc::new(RefCell::new(S { v: 10 }));
    let vs: Value<S> = Rc::new(RefCell::new(S { v: 10 }));
    assert!((({ S::operator_add_1(LvalueRef::bind(s.as_pointer()), 1,) }) == 11));
    assert!((({ S::operator_add_2(LvalueRef::bind(cs.as_pointer()), 1,) }) == 12));
    assert!((({ S::operator_add_3(LvalueRef::bind(vs.as_pointer()), 1,) }) == 13));
    assert!((({ S::operator_sub_4(LvalueRef::bind(s.as_pointer()), 1,) }) == 9));
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                S::operator_sub_5(
                    RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(S { v: 10 })))),
                    1,
                )
            }) == 8)
        )
    };
    assert!((({ S::operator_mul_6(LvalueRef::bind(s.as_pointer()), 3,) }) == 30));
    assert!((({ S::operator_mul_6(LvalueRef::bind(cs.as_pointer()), 3,) }) == 30));
    {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                S::operator_mul_7(
                    RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(S { v: 10 })))),
                    3,
                )
            }) == 60)
        )
    };
    assert!((({ S::operator_index_8(LvalueRef::bind(s.as_pointer()), 2,) }) == 12));
    assert!((({ S::operator_index_9(LvalueRef::bind(cs.as_pointer()), 2,) }) == 112));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
