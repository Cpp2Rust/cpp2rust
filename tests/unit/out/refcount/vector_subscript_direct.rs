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
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.x) + this.with(|__s| __s.y));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub points: CxxVector<Point>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, values)));
        DefaultConstructible::default_constructor((field_ptr!(this, points)));
    }
}
pub fn push_and_index_0(v: LvalueRef<CxxVector<i32>>) -> i32 {
    let v = v.as_pointer();
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(42))).as_pointer()).bind_rvalue(),
    );
    return (((CxxVector::size(((v).clone()).bind_lvalue_const())) as i32) - 1);
}
pub fn sum_ref_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = v.as_pointer();
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((v).clone()).bind_lvalue_const()) }) {
            'for_body: {
                s += ((CxxVector::element_const(((v).clone()).bind_lvalue_const(), (i))
                    .bind_lvalue_const())
                .as_pointer()
                .read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(10);
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 10)
    );
    {
        (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 5)
    };
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 4))
    );
    let __rhs = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .read());
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(__rhs);
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
    );
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .write(0);
    assert!(
        (((CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read()) as usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 7)
    );
    let mut i: i32 = 0;
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (i.postfix_inc() as usize)).bind_lvalue())
        .as_pointer()
        .write(3);
    assert!(
        ((i == 1)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    assert!(
        (((CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            (({ push_and_index_0(LvalueRef::bind(v.as_pointer()),) }) as usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 42)
    );
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (({ push_and_index_0(LvalueRef::bind(v.as_pointer())) }) as usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(5);
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 5))
    );
    let mut p: Ptr<i32> = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize))
        .bind_lvalue())
    .as_pointer());
    p.write(9);
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 9)
    );
    assert!((({ sum_ref_1(LvalueRef::bind(v.as_pointer()),) }) == ((((3 + 0) + 9) + 42) + 5)));
    object!(h, Holder::constructor_1());
    CxxVector::resize(
        (field_ptr!(h.as_pointer(), values)).bind_lvalue(),
        (2_usize),
    );
    (CxxVector::element(
        (field_ptr!(h.as_pointer(), values)).bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(6);
    CxxVector::push_back_rvalue(
        (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
        ((Rc::new(RefCell::new(Point { x: 1, y: 2 }))).as_pointer()).bind_rvalue(),
    );
    field!(
        (CxxVector::element(
            (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_pointer(),
        y
    )
    .write(5);
    assert!(
        (((CxxVector::element(
            (field_ptr!(h.as_pointer(), values)).bind_lvalue(),
            (1_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 6)
    );
    assert!(
        (({
            Point::sum(LvalueRef::bind(
                (CxxVector::element(
                    (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
                    (0_usize),
                )
                .bind_lvalue())
                .as_pointer(),
            ))
        }) == 6)
    );
    let mut hp: Ptr<Holder> = (h.as_pointer());
    let __rhs = (((CxxVector::element((field_ptr!(hp, values)).bind_lvalue(), (1_usize))
        .bind_lvalue())
    .as_pointer()
    .read())
        + 1);
    (CxxVector::element((field_ptr!(hp, values)).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(__rhs);
    let __rhs = ((CxxVector::element((field_ptr!(hp, values)).bind_lvalue(), (0_usize))
        .bind_lvalue())
    .as_pointer()
    .read());
    field!(
        (CxxVector::element((field_ptr!(hp, points)).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer(),
        x
    )
    .write(__rhs);
    assert!(
        ((((CxxVector::element(
            (field_ptr!(h.as_pointer(), values)).bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 7)
            && ((CxxVector::element(
                (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.x)
                == 7))
    );
    let mut q: Point = (*(CxxVector::element(
        (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
        (0_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .upgrade()
    .deref());
    q.x = 0;
    assert!(
        ((CxxVector::element(
            (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.x)
            == 7)
    );
    object!(grid, (CxxVector<CxxVector<i32>>), |grid| {
        DefaultConstructible::default_constructor((grid.clone()))
    });
    {
        temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (grid.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::constructor(
                    (__tmp_0.as_pointer()),
                    (
                        (3_usize),
                        ((Rc::new(RefCell::new(0))).as_pointer()).bind_lvalue_const()
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (grid.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::constructor(
                    (__tmp_1.as_pointer()),
                    (
                        (3_usize),
                        ((Rc::new(RefCell::new(0))).as_pointer()).bind_lvalue_const()
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    (CxxVector::element(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer())
        .bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(8);
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 8)
            && (((CxxVector::element(
                ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer())
                .bind_lvalue(),
                (2_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read())
                == 0))
    );
    let __rhs = ((CxxVector::element(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer())
        .bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .read());
    (CxxVector::element(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer())
        .bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(__rhs);
    let __rhs = ((CxxVector::element(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer())
        .bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .read());
    {
        (CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer())
            .bind_lvalue(),
            (0_usize),
        )
        .bind_lvalue())
        .as_pointer()
        .with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer())
            .bind_lvalue(),
            (1_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 8)
            && (((CxxVector::element(
                ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer())
                .bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read())
                == 8))
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(([4, 5, 6]))));
    let __rhs = ({ (*a.borrow())[0_usize] } + { (*a.borrow())[2_usize] });
    (*a.borrow_mut())[1_usize] = __rhs;
    assert!(({ (*a.borrow())[1_usize] } == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
