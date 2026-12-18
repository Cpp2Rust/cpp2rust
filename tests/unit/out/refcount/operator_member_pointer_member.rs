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
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Table {}
impl Table {
    pub fn operator_index(mut i: i32) -> LvalueRef<i32> {
        return LvalueRef::bind(table_0.with(|v| v.decay()).offset(i));
    }
}
thread_local!(
    pub static table_0: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([7, 8, 9])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub data: Box<[i32]>,
    #[offset(12)]
    #[byte_size(4)]
    pub inner: Inner,
}
impl S {
    pub fn operator_index_1(this: LvalueRef<Self>, mut i: i32) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, data).offset((i) as isize));
    }
    pub fn operator_index_2(this: LvalueRef<Const<Self>>, mut i: i32) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, data).offset((i) as isize));
    }
    pub fn operator_deref(this: LvalueRef<Self>) -> LvalueRef<Inner> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, inner));
    }
    pub fn operator_arrow(this: LvalueRef<Self>) -> Ptr<Inner> {
        let this = this.as_pointer();
        return (field_ptr!(this, inner));
    }
    pub fn operator_addr(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return (array_field_ptr!(this, data).offset((0) as isize));
    }
}
operators!(
    S,
    indirection = |__lhs: LvalueRef<S>| -> LvalueRef<Inner> {
        (LvalueRef::bind(({ S::operator_deref(LvalueRef::bind((__lhs).clone())) }).as_pointer()))
    },
);
operators!(
    S,
    class_member_access = |__lhs: LvalueRef<S>| -> Ptr<Inner> {
        ({ S::operator_arrow(LvalueRef::bind((__lhs).clone())) })
    },
);
operators!(
    S,
    address_of = |__lhs: LvalueRef<S>| -> Ptr<i32> {
        ({ S::operator_addr(LvalueRef::bind((__lhs).clone())) })
    },
);
operators!(
    S,
    i32,
    subscripting = |__lhs, __rhs| -> LvalueRef<Const<i32>> {
        (LvalueRef::bind(
            ({ S::operator_index_2(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
                .as_pointer(),
        ))
    },
);
operators!(
    S,
    i32,
    subscripting = |__lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> LvalueRef<i32> {
        (LvalueRef::bind(
            ({ S::operator_index_1(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
                .as_pointer(),
        ))
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S {
        data: Box::<[_]>::from([1, 2, 3]),
        inner: Inner { x: 9 },
    }));
    assert!(
        ((({ S::operator_index_1(LvalueRef::bind(s.as_pointer()), 1,) })
            .as_pointer()
            .read())
            == 2)
    );
    ({ S::operator_index_1(LvalueRef::bind(s.as_pointer()), 1) })
        .as_pointer()
        .write(20);
    assert!(
        ((({ S::operator_index_1(LvalueRef::bind(s.as_pointer()), 1,) })
            .as_pointer()
            .read())
            == 20)
    );
    let cs: Ptr<S> = s.as_pointer();
    assert!(
        ((({ S::operator_index_2(LvalueRef::bind((cs).clone()), 2,) })
            .as_pointer()
            .read())
            == 3)
    );
    assert!(
        (({ S::operator_deref(LvalueRef::bind(s.as_pointer()),) })
            .as_pointer()
            .with(|__s| (__s).x)
            == 9)
    );
    field!(
        ({ S::operator_deref(LvalueRef::bind(s.as_pointer()),) }).as_pointer(),
        x
    )
    .write(10);
    assert!((({ S::operator_arrow(LvalueRef::bind(s.as_pointer()),) }).with(|__s| __s.x) == 10));
    field!(({ S::operator_arrow(LvalueRef::bind(s.as_pointer()),) }), x).write(11);
    assert!(({ (*s.borrow()).inner.x } == 11));
    let mut p: Ptr<i32> = ({ S::operator_addr(LvalueRef::bind(s.as_pointer())) });
    assert!(((p.read()) == 1));
    p.write(5);
    assert!(((array_elem!(s.as_pointer(), data, 0).read()) == 5));
    let t: Value<Table> = Rc::new(RefCell::new(<Table>::default()));
    assert!(((({ Table::operator_index(1,) }).as_pointer().read()) == 8));
    ({ Table::operator_index(1) }).as_pointer().write(80);
    assert!(
        (({
            let __idx0 = (1) as usize;
            table_0.with(|rc| rc.borrow()[__idx0])
        }) == 80)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = table_0.with(|_| ());
}
