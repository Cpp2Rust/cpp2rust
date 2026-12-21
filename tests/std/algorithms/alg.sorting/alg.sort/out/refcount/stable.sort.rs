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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p4_function_pointer_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
pub fn by_key_0(
    a: LvalueRef<Const<p4_function_pointer_Item>>,
    b: LvalueRef<Const<p4_function_pointer_Item>>,
) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.key) } < { b.with(|__s| __s.key) });
}
pub fn test_1() {
    object!(v, (CxxVector<p4_function_pointer_Item>), |v| {
        Constructor::construct(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_function_pointer_Item { key: 3, payload: 0 },
                    p4_function_pointer_Item { key: 1, payload: 1 },
                    p4_function_pointer_Item { key: 3, payload: 2 },
                    p4_function_pointer_Item { key: 2, payload: 3 },
                    p4_function_pointer_Item { key: 1, payload: 4 },
                ]))))
                .decay()),
                5,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<p4_function_pointer_Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<p4_function_pointer_Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(FnPtr::<
                fn(
                    LvalueRef<Const<p4_function_pointer_Item>>,
                    LvalueRef<Const<p4_function_pointer_Item>>,
                ) -> bool,
            >::new(by_key_0))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 1))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 4))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 3))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 0))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)))
                .as_pointer()
                .with(|__s| __s.payload)
                == 2))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_function_object_Descending {}
impl p4_function_object_Descending {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_pointer();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } > { (b.read()) });
    }
}
pub fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([2, 5, 1, 4, 3,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_3,
                (__tmp_3.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(<p4_function_object_Descending>::default()))).as_pointer())
                .bind_parameter_object(),
        )
    };
    assert!(
        ((((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 5)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).read()) == 1))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_int_result_ByRemainder {
    #[offset(0)]
    pub divisor: i32,
}
impl p4_int_result_ByRemainder {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.as_pointer();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return (({ ({ (a.read()) } % { this.with(|__s| __s.divisor) }) } < {
            ({ (b.read()) } % { this.with(|__s| __s.divisor) })
        }) as i32);
    }
}
pub fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 4, 6, 7,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_4,
                (__tmp_4.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_5,
                (__tmp_5.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(p4_int_result_ByRemainder { divisor: 3 }))).as_pointer())
                .bind_parameter_object(),
        )
    };
    assert!(
        ((((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 6))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 7))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).read()) == 5))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_function_object_Descending {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        })
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_int_result_ByRemainder {
    type InvocableResult = i32;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> i32 {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        })
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_function_pointer_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_function_pointer_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
