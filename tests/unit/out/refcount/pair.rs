extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p1: Value<(Value<f64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as f64))),
        Rc::new(RefCell::new(2)),
    )));
    assert!(({ ((*(*p1.borrow()).0.borrow()) == 1_f64) }));
    assert!(({ ((*(*p1.borrow()).1.borrow()) == 2) }));
    let p2: Value<(Value<f64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((3 as f64))),
        Rc::new(RefCell::new(4)),
    )));
    assert!(({ ((*(*p2.borrow()).0.borrow()) == 3_f64) }));
    assert!(({ ((*(*p2.borrow()).1.borrow()) == 4) }));
    let p3: Value<(Value<f64>, Value<i32>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(5)),
            Rc::new(RefCell::new(6)),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => {
                let __first: Value<f64> = Rc::new(RefCell::new(<f64>::zero_init()));
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<i32> = Rc::new(RefCell::new(<i32>::zero_init()));
                ConstructibleFrom::constructor(
                    &__second.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer(),
                    ),),
                );
                (__first, __second)
            }
        },
    ));
    assert!(({ ((*(*p3.borrow()).0.borrow()) == 5_f64) }));
    assert!(({ ((*(*p3.borrow()).1.borrow()) == 6) }));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2])));
    let mut n: u32 = 2_u32;
    let const_ptr_pairs: Value<Vec<(Value<Ptr<i32>>, Value<u64>)>> =
        Rc::new(RefCell::new(Vec::from_fn(1_usize, |_| {
            (
                Rc::new(RefCell::new(Ptr::<i32>::null())),
                Rc::new(RefCell::new(0_u64)),
            )
        })));
    match (
        const_ptr_pairs.decay().offset(0_usize),
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(arr.decay().offset((1) as isize))),
            Rc::new(RefCell::new(n)),
        )))
        .as_pointer(),
    ) {
        (__tmp_1, __tmp_2) => {
            let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(<Ptr<i32>>::zero_init()));
            ConstructibleFrom::constructor(
                &__first.as_pointer(),
                (RvalueRef::<Ptr<i32>>::bind(
                    (*__tmp_2.upgrade().deref()).0.as_pointer(),
                ),),
            );
            let __second: Value<u64> = Rc::new(RefCell::new(<u64>::zero_init()));
            ConstructibleFrom::constructor(
                &__second.as_pointer(),
                (RvalueRef::<u32>::bind(
                    (*__tmp_2.upgrade().deref()).1.as_pointer(),
                ),),
            );
            MoveAssignable::move_assign(
                &(*__tmp_1.upgrade().deref()).0.as_pointer(),
                RvalueRef::<Ptr<i32>>::bind(__first.as_pointer()),
            );
            MoveAssignable::move_assign(
                &(*__tmp_1.upgrade().deref()).1.as_pointer(),
                RvalueRef::<u64>::bind(__second.as_pointer()),
            );
        }
    };
    assert!(
        ({
            (((*(*const_ptr_pairs.borrow())[0_usize].0.borrow()).read()) == 2)
                && ((*(*const_ptr_pairs.borrow())[0_usize].1.borrow()) == 2_u64)
        })
    );
    let p: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let q: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let mut f: Ptr<i32> = ((*p.borrow()).0.as_pointer());
    {
        assign!((*p.borrow()).0 = (*q.borrow()).0);
        assign!((*p.borrow()).1 = (*q.borrow()).1);
    };
    assert!(((f.read()) == 3));
    let alias: Ptr<(Value<i32>, Value<i32>)> = p.as_pointer();
    {
        assign!((*p.borrow()).0 = (*alias.upgrade().deref()).0);
        assign!((*p.borrow()).1 = (*alias.upgrade().deref()).1);
    };
    assert!(((f.read()) == 3));
    let a: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let mut pa: Ptr<i32> = ((*a.borrow()).0.as_pointer());
    let b: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(cpp_move!((*a.borrow()).0.as_pointer()))),
        Rc::new(RefCell::new(cpp_move!((*a.borrow()).1.as_pointer()))),
    )));
    pa.write(9);
    assert!(({ ((*(*b.borrow()).0.borrow()) == 1) }));
    assert!(({ ((*(*a.borrow()).0.borrow()) == 9) }));
    let d: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let s: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let mut pd: Ptr<i32> = ((*d.borrow()).0.as_pointer());
    let mut ps: Ptr<i32> = ((*s.borrow()).0.as_pointer());
    {
        assign!((*d.borrow()).0 = RvalueRef((*s.borrow()).0));
        assign!((*d.borrow()).1 = RvalueRef((*s.borrow()).1));
    };
    assert!(((pd.read()) == 3));
    ps.write(5);
    assert!(({ ((*(*d.borrow()).0.borrow()) == 3) }));
    assert!(({ ((*(*s.borrow()).0.borrow()) == 5) }));
    let w: Value<(Value<i64>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as i64))),
        Rc::new(RefCell::new((2 as i64))),
    )));
    let narrow: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let mut pw: Ptr<i64> = ((*w.borrow()).0.as_pointer());
    {
        let __first: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*narrow.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*narrow.borrow()).1.as_pointer(),
            ),),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).0.as_pointer(),
            RvalueRef::<i64>::bind(__first.as_pointer()),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).1.as_pointer(),
            RvalueRef::<i64>::bind(__second.as_pointer()),
        );
    };
    assert!(((pw.read()) == 3_i64));
    let m: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(5)),
        Rc::new(RefCell::new(6)),
    )));
    {
        let __first: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (RvalueRef::<i32>::bind((*m.borrow()).0.as_pointer()),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (RvalueRef::<i32>::bind((*m.borrow()).1.as_pointer()),),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).0.as_pointer(),
            RvalueRef::<i64>::bind(__first.as_pointer()),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).1.as_pointer(),
            RvalueRef::<i64>::bind(__second.as_pointer()),
        );
    };
    assert!(((pw.read()) == 5_i64));
    (*(*{
        assign!((*p.borrow()).0 = (*q.borrow()).0);
        assign!((*p.borrow()).1 = (*q.borrow()).1);
        p.as_pointer()
    }
    .upgrade()
    .deref())
    .1
    .borrow_mut()) = 7;
    assert!(({ ((*(*p.borrow()).1.borrow()) == 7) && ((*(*q.borrow()).1.borrow()) == 4) }));
    (*(*{
        assign!((*d.borrow()).0 = RvalueRef((*q.borrow()).0));
        assign!((*d.borrow()).1 = RvalueRef((*q.borrow()).1));
        d.as_pointer()
    }
    .upgrade()
    .deref())
    .0
    .borrow_mut()) = 8;
    assert!(({ ((*(*d.borrow()).0.borrow()) == 8) && ((*(*d.borrow()).1.borrow()) == 4) }));
    (*(*{
        let __first: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*narrow.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*narrow.borrow()).1.as_pointer(),
            ),),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).0.as_pointer(),
            RvalueRef::<i64>::bind(__first.as_pointer()),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).1.as_pointer(),
            RvalueRef::<i64>::bind(__second.as_pointer()),
        );
        w.as_pointer()
    }
    .upgrade()
    .deref())
    .1
    .borrow_mut()) = 9_i64;
    assert!(({ ((*(*w.borrow()).0.borrow()) == 3_i64) && ((*(*w.borrow()).1.borrow()) == 9_i64) }));
    (*(*{
        let __first: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (RvalueRef::<i32>::bind((*narrow.borrow()).0.as_pointer()),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (RvalueRef::<i32>::bind((*narrow.borrow()).1.as_pointer()),),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).0.as_pointer(),
            RvalueRef::<i64>::bind(__first.as_pointer()),
        );
        MoveAssignable::move_assign(
            &(*w.borrow()).1.as_pointer(),
            RvalueRef::<i64>::bind(__second.as_pointer()),
        );
        w.as_pointer()
    }
    .upgrade()
    .deref())
    .0
    .borrow_mut()) = 10_i64;
    assert!(({ ((pw.read()) == 10_i64) && ((*(*w.borrow()).1.borrow()) == 4_i64) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
