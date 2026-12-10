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
    pub fn sum(this: Ptr<Self>) -> i32 {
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
pub fn push_and_index_0(v: Ptr<CxxVector<i32>>) -> i32 {
    {
        temporary!(__tmp_0: Value<i32 >);
        CxxVector::push_back_rvalue(
            ((v).clone()).bind_lvalue(),
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(42)));
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    return (((CxxVector::size(((v).clone()).bind_lvalue_const())) as i32) - 1);
}
pub fn sum_ref_1(v: Ptr<CxxVector<i32>>) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((v).clone()).bind_lvalue_const()) }) {
            'for_body: {
                s += (CxxVector::element_const(((v).clone()).bind_lvalue_const(), i).read());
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
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_2: Value<Box<[ i32 ]> > );
        temporary!(__tmp_1: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (v.clone()),
            (({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_2 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                            __tmp_2.decay()
                        },
                        3
                    )))
                );
                __tmp_1.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).write(10);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 10));
    {
        CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with_mut(|__v| *__v = *__v + 5)
    };
    CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).with_mut(|__v| __v.postfix_inc());
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 7)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()) == 4)
    );
    let __rhs = (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read());
    CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).write(__rhs);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 7));
    CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).write(0);
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) as usize)
        )
        .read())
            == 7)
    );
    let mut i: i32 = 0;
    CxxVector::element((v.as_pointer()).bind_lvalue(), (i.postfix_inc() as usize)).write(3);
    assert!(
        (i == 1) && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 3)
    );
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            (({ push_and_index_0(v.as_pointer(),) }) as usize)
        )
        .read())
            == 42)
    );
    CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (({ push_and_index_0(v.as_pointer()) }) as usize),
    )
    .write(5);
    assert!(
        (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).read()) == 5)
    );
    let mut p: Ptr<i32> = (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize));
    p.write(9);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()) == 9));
    assert!((({ sum_ref_1(v.as_pointer(),) }) == ((((3 + 0) + 9) + 42) + 5)));
    object!(h, Holder::constructor_1());
    CxxVector::resize((field_ptr!(h.as_pointer(), values)).bind_lvalue(), 2_usize);
    CxxVector::element((field_ptr!(h.as_pointer(), values)).bind_lvalue(), 1_usize).write(6);
    {
        temporary!(__tmp_3: Value<Point >);
        CxxVector::push_back_rvalue(
            (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
            ({
                temporary!(__tmp_3 = Rc::new(RefCell::new(Point { x: 1, y: 2 })));
                __tmp_3.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    field!(
        CxxVector::element((field_ptr!(h.as_pointer(), points)).bind_lvalue(), 0_usize),
        y
    )
    .write(5);
    assert!(
        ((CxxVector::element((field_ptr!(h.as_pointer(), values)).bind_lvalue(), 1_usize).read())
            == 6)
    );
    assert!(
        (({
            Point::sum(CxxVector::element(
                (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
                0_usize,
            ))
        }) == 6)
    );
    let mut hp: Ptr<Holder> = (h.as_pointer());
    let __rhs = ((CxxVector::element((field_ptr!(hp, values)).bind_lvalue(), 1_usize).read()) + 1);
    CxxVector::element((field_ptr!(hp, values)).bind_lvalue(), 0_usize).write(__rhs);
    let __rhs = (CxxVector::element((field_ptr!(hp, values)).bind_lvalue(), 0_usize).read());
    field!(
        CxxVector::element((field_ptr!(hp, points)).bind_lvalue(), 0_usize),
        x
    )
    .write(__rhs);
    assert!(
        ((CxxVector::element((field_ptr!(h.as_pointer(), values)).bind_lvalue(), 0_usize).read())
            == 7)
            && (CxxVector::element((field_ptr!(h.as_pointer(), points)).bind_lvalue(), 0_usize)
                .with(|__s| __s.x)
                == 7)
    );
    let mut q: Point =
        (*CxxVector::element((field_ptr!(h.as_pointer(), points)).bind_lvalue(), 0_usize)
            .upgrade()
            .deref());
    q.x = 0;
    assert!(
        (CxxVector::element((field_ptr!(h.as_pointer(), points)).bind_lvalue(), 0_usize)
            .with(|__s| __s.x)
            == 7)
    );
    object!(grid, CxxVector<CxxVector<i32>>, |grid| {
        DefaultConstructible::default_constructor((grid.clone()))
    });
    {
        temporary!(__tmp_5: Value<i32 >);
        temporary!(__tmp_4: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (grid.as_pointer()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_4,
                    Constructor::constructor(
                        (__tmp_4.as_pointer()),
                        (
                            3_usize,
                            ({
                                temporary!(__tmp_5 = Rc::new(RefCell::new(0)));
                                __tmp_5.as_pointer()
                            })
                            .bind_lvalue_const()
                        )
                    )
                );
                __tmp_4.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_7: Value<i32 >);
        temporary!(__tmp_6: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (grid.as_pointer()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_6,
                    Constructor::constructor(
                        (__tmp_6.as_pointer()),
                        (
                            3_usize,
                            ({
                                temporary!(__tmp_7 = Rc::new(RefCell::new(0)));
                                __tmp_7.as_pointer()
                            })
                            .bind_lvalue_const()
                        )
                    )
                );
                __tmp_6.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    CxxVector::element(
        (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        2_usize,
    )
    .write(8);
    assert!(
        ((CxxVector::element(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
            2_usize
        )
        .read())
            == 8)
            && ((CxxVector::element(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
                2_usize
            )
            .read())
                == 0)
    );
    let __rhs = (CxxVector::element(
        (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        2_usize,
    )
    .read());
    CxxVector::element(
        (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )
    .write(__rhs);
    let __rhs = (CxxVector::element(
        (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )
    .read());
    {
        CxxVector::element(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
            0_usize,
        )
        .with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ((CxxVector::element(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
            1_usize
        )
        .read())
            == 8)
            && ((CxxVector::element(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
                0_usize
            )
            .read())
                == 8)
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from([4, 5, 6])));
    (*a.borrow_mut())[1_usize] = ({ (*a.borrow())[0_usize] } + { (*a.borrow())[2_usize] });
    assert!(({ (*a.borrow())[1_usize] } == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
