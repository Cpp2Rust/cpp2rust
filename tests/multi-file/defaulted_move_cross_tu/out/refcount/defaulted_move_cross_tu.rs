#![feature(arbitrary_self_types)]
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub n: Box<[i32]>,
}
impl S {
    pub fn constructor_1(self: Ptr<Self>, x: i32) {
        let x: Value<i32> = Rc::new(RefCell::new(x));
        Constructor::construct(
            (field_ptr!(self, v)),
            (
                ({ ((*x.borrow()) as usize) }),
                (x.as_pointer()).bind_lvalue_const(),
            ),
        );
        field!(self, n).write(Box::<[_]>::from([(*x.borrow()), ((*x.borrow()) + 1)]));
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct((field_ptr!(self, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(self, n).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).n[(__i) as usize],
        )));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl T {
    pub fn size(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return ((CxxVector::size((field_ptr!(this, v)).bind_lvalue_const())) as i32);
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<T>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct((field_ptr!(self, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, v)), ());
    }
}
pub fn sum_0(s: LvalueRef<Const<S>>) -> i32 {
    let s = s.as_pointer();
    return ({
        ({ ((CxxVector::size((field_ptr!(s, v)).bind_lvalue_const())) as i32) } + {
            (array_elem!(s, n, 0).read())
        })
    } + { (array_elem!(s, n, 1).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!((({ sum_0(LvalueRef::bind(s.as_pointer()),) }) == 7));
    assert!((({ shuffle_1(3,) }) == 10));
    object!(t, (T), |t| {
        Constructor::construct(
            (field_ptr!(t.clone(), v)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    assert!((({ t.as_pointer().bind_lvalue_const().size() }) == 2));
    return 0;
}
pub fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S::constructor_3(RvalueRef::bind(a.as_pointer())));
    assert!((CxxVector::empty((field_ptr!(a.as_pointer(), v)).bind_lvalue_const())));
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!((CxxVector::empty((field_ptr!(b.as_pointer(), v)).bind_lvalue_const())));
    object!(t, (T), |t| {
        Constructor::construct(
            (field_ptr!(t.clone(), v)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    object!(u, T::constructor_3(RvalueRef::bind(t.as_pointer())));
    object!(w, T::constructor_1());
    assign!(w = RvalueRef(u));
    assert!(
        (((({ t.as_pointer().bind_lvalue_const().size() }) == 0)
            && (({ u.as_pointer().bind_lvalue_const().size() }) == 0))
            && (({ w.as_pointer().bind_lvalue_const().size() }) == 1))
    );
    return ({ sum_0(LvalueRef::bind(c.as_pointer())) });
}
pub fn __cpp2rust_init_globals() {}
