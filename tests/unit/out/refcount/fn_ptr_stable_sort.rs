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
pub struct Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn Compare_0(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.key) } < { b.with(|__s| __s.key) });
}
pub fn CompareDesc_1(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.key) } > { b.with(|__s| __s.key) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<Item>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Item { key: 3, value: 30 }))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Item { key: 1, value: 10 }))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Item { key: 2, value: 20 }))).as_pointer()).bind_rvalue(),
    );
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Item> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if (Compare_0).call(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Less
                } else if (Compare_0).call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 1)
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 2)
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 3)
    );
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_3,
                (__tmp_3.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Item> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if (CompareDesc_1).call(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Less
                } else if (CompareDesc_1).call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 3)
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 2)
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
            .as_pointer()
            .with(|__s| __s.key)
            == 1)
    );
    assert!(
        ({
            (Compare_0)(
                LvalueRef::bind(
                    (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize))).as_pointer(),
                ),
                LvalueRef::bind(
                    (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),
                ),
            )
        })
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
