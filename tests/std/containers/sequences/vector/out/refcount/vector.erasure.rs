extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 1, 3, 1,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (CxxVector::erase_value(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 3)
    );
    assert!(
        (CxxVector::erase_value(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(4))).as_pointer()).bind_lvalue_const()
        ) == 0_usize)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_erase_records_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
impl p1_erase_records_Item {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_erase_records_Item>) -> bool {
        return ({ this.with(|__s| __s.key) } == { other.with(|__s| __s.key) });
    }
}
operators!(
    p1_erase_records_Item,
    is_equal = |__lhs, __rhs| {
        ({ p1_erase_records_Item::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_erase_records_Item::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_1() {
    object!(v, (CxxVector<p1_erase_records_Item>), |v| {
        Constructor::constructor(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p1_erase_records_Item {
                        key: 1,
                        payload: 10,
                    },
                    p1_erase_records_Item {
                        key: 2,
                        payload: 20,
                    },
                    p1_erase_records_Item {
                        key: 1,
                        payload: 30,
                    },
                    p1_erase_records_Item {
                        key: 3,
                        payload: 40,
                    },
                ]))))
                .decay(),
                4,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        (CxxVector::erase_value(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(p1_erase_records_Item { key: 1, payload: 0 }))).as_pointer())
                .bind_lvalue_const()
        ) == 2_usize)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.key) == 2)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)
                .with(|__s| __s.payload)
                == 20)
    );
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.key) == 3)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.payload)
                == 40)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
impl
    Cpp17EqualityComparable<
        p1_erase_records_Item,
        LvalueRef<Const<p1_erase_records_Item>>,
        LvalueRef<Const<p1_erase_records_Item>>,
    > for p1_erase_records_Item
{
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p1_erase_records_Item>>,
        b: LvalueRef<Const<p1_erase_records_Item>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ p1_erase_records_Item::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(
        a: LvalueRef<Const<p1_erase_records_Item>>,
        b: LvalueRef<Const<p1_erase_records_Item>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_0: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(
                            ({ p1_erase_records_Item::operator_eq((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_0.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {}
