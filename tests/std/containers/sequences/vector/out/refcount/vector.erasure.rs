extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 1, 3, 1,])))).decay()),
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
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 3))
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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_erase_records_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
impl p1_erase_records_Item {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_erase_records_Item>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.key) } == { other.with(|__s| __s.key) });
    }
}
pub fn test_1() {
    object!(v, (CxxVector<p1_erase_records_Item>), |v| {
        Constructor::construct(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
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
                .decay()),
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
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 20))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 40))
    );
}
pub fn is_odd_2(value: LvalueRef<Const<i32>>) -> bool {
    let value = value.as_pointer();
    return (((value.read()) % 2) != 0);
}
pub fn is_negative_3(mut value: i32) -> bool {
    return (value < 0);
}
pub fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (CxxVector::erase_if(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(
                FnPtr::<fn(LvalueRef<Const<i32>>) -> bool>::new(is_odd_2)
            )))
            .as_pointer())
            .bind_parameter_object()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 4))
    );
    assert!(
        (CxxVector::erase_if(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(FnPtr::<fn(i32) -> bool>::new(is_negative_3)))).as_pointer())
                .bind_parameter_object()
        ) == 0_usize)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p2_erase_if_function_object_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_erase_if_function_object_KeyIs {
    #[offset(0)]
    pub key: i32,
}
impl p2_erase_if_function_object_KeyIs {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        item: LvalueRef<Const<p2_erase_if_function_object_Item>>,
    ) -> bool {
        let this = this.as_pointer();
        let item = item.as_pointer();
        return ({ item.with(|__s| __s.key) } == { this.with(|__s| __s.key) });
    }
}
pub fn test_5() {
    object!(v, (CxxVector<p2_erase_if_function_object_Item>), |v| {
        Constructor::construct(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p2_erase_if_function_object_Item {
                        key: 1,
                        payload: 10,
                    },
                    p2_erase_if_function_object_Item {
                        key: 2,
                        payload: 20,
                    },
                    p2_erase_if_function_object_Item {
                        key: 1,
                        payload: 30,
                    },
                    p2_erase_if_function_object_Item {
                        key: 3,
                        payload: 40,
                    },
                ]))))
                .decay()),
                4,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        (CxxVector::erase_if(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(p2_erase_if_function_object_KeyIs { key: 1 }))).as_pointer())
                .bind_parameter_object()
        ) == 2_usize)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 20))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 40))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_erase_if_int_result_Remainder {
    #[offset(0)]
    pub divisor: i32,
}
impl p2_erase_if_int_result_Remainder {
    pub fn operator_call(this: LvalueRef<Const<Self>>, value: LvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let value = value.as_pointer();
        return ({ (value.read()) } % { this.with(|__s| __s.divisor) });
    }
}
pub fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([3, 4, 6, 7, 9,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (CxxVector::erase_if(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(p2_erase_if_int_result_Remainder {
                divisor: 3,
            })))
            .as_pointer())
            .bind_parameter_object()
        ) == 2_usize)
    );
    assert!(
        ((((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 3))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 6))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()) == 9))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p1_erase_records_Item
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Invocable<(LvalueRef<p2_erase_if_function_object_Item>,)>
    for p2_erase_if_function_object_KeyIs
{
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<p2_erase_if_function_object_Item>,)) -> bool {
        let (args,) = __args;
        let f = f.as_pointer();
        let args = args.as_pointer();
        ({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
    }
}
impl Invocable<(LvalueRef<i32>,)> for p2_erase_if_int_result_Remainder {
    type InvocableResult = i32;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>,)) -> i32 {
        let (args,) = __args;
        let f = f.as_pointer();
        let args = args.as_pointer();
        ({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p1_erase_records_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_erase_if_function_object_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p1_erase_records_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_erase_if_function_object_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
