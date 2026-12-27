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
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<CxxVector<i32>>,
    #[offset(8)]
    #[byte_size(24)]
    pub vec_: CxxVector<i32>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(this, ref_).write(({ (*_a0.upgrade().deref()).ref_.clone() }).clone());
        CxxVector::construct(
            (field_ptr!(this, vec_)),
            ((field_ptr!(_a0, vec_)).bind_rvalue(),),
        );
    }
}
pub fn pick_0(
    a: LvalueRef<CxxVector<i32>>,
    b: LvalueRef<CxxVector<i32>>,
    mut first: bool,
) -> LvalueRef<CxxVector<i32>> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return LvalueRef::bind(if first { (a).clone() } else { (b).clone() });
}
pub fn sum_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = v.const_cast();
    let mut total: i32 = 0;
    {
        let it: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*v.upgrade().deref()).begin()));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                .bind_lvalue_const(),
        ) {
            'for_body: {
                total += ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    return ({ total } + { (({ (*v.upgrade().deref()).at((0_usize)) }).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(h, (Holder), |h| {
        (field_ptr!(h.clone(), ref_)).write(v.as_pointer());
        CxxVector::construct(
            (field_ptr!(h.clone(), vec_)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    assert!(((({ (*{ (*h.borrow()).ref_.clone() }.upgrade().deref()).data() }).read()) == 1));
    ({ (*{ (*h.borrow()).ref_.clone() }.upgrade().deref()).front() }).write(9);
    assert!(((({ (*v.borrow()).element((0_usize)) }).read()) == 9));
    ({ (*{ (*h.borrow()).ref_.clone() }.upgrade().deref()).front() }).write(1);
    assert!(((({ ((*h.borrow()).vec_).back() }).read()) == 5));
    let mut p: Ptr<CxxVector<i32>> = (field_ptr!(h.as_pointer(), vec_));
    assert!(((({ (*p.upgrade().deref()).data() }).read()) == 4));
    ({
        (*({
            pick_0(
                LvalueRef::bind(v.as_pointer()),
                LvalueRef::bind(field_ptr!(h.as_pointer(), vec_)),
                false,
            )
        })
        .as_pointer()
        .upgrade()
        .deref())
        .front()
    })
    .write(7);
    assert!(((({ ((*h.borrow()).vec_).element((0_usize)) }).read()) == 7));
    let m: Value<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    CxxVector::push_back(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_0,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_0), || CxxVector::zero_init()) })
            }
        })
        .bind_lvalue(),
        (8),
    );
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((Indirection::indirection(
                (temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        (*match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                            (__tmp_2,) => {
                                ({
                                    (*m.borrow_mut())
                                        .subscript_move((__tmp_2), || CxxVector::zero_init())
                                })
                            }
                        }
                        .upgrade()
                        .deref())
                        .begin()
                    ))
                ))
                .bind_lvalue_const()
            ))
            .as_pointer()
            .read())
                == 8)
        )
    };
    let c: Ptr<CxxVector<i32>> = v.as_pointer();
    assert!(((({ (*c.upgrade().deref()).at((2_usize)) }).read()) == 3));
    assert!((({ sum_1(LvalueRef::bind(v.as_pointer()),) }) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
