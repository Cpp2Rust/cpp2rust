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
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , 4 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )));
    {
        (*it.borrow_mut()).iter_inc();
    };
    let r: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::erase(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from((*it.borrow_mut()).iter_post_inc()),
    )));
    assert!(((({ (*r.borrow()).iter_deref() }).read()) == 3));
    assert!(
        (CxxVector::size(
            (v.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    let it2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )));
    {
        (*r.borrow_mut()) = ({
            let __tmp_0: Value<i32> = Rc::new(RefCell::new(9));
            CxxVector::insert_rvalue(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                <RandomAccessIterator<i32>>::from((*it2.borrow_mut()).iter_post_inc()),
                (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
            )
        });
    };
    assert!(
        (((({ (*r.borrow()).iter_deref() }).read()) == 9)
            && ((CxxVector::element(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 9))
            && (CxxVector::size(
                (v.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 4_usize)
    );
    let c: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = v.as_pointer();
    let mut i: i32 = 1;
    assert!(
        ((CxxVector::at_const(
            ((c).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
            (i.postfix_inc() as usize)
        )
        .read())
            == 1)
            && (i == 2)
    );
    let w: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 10 , 20 , 30 , 40 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let a: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::end(
        (w.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )));
    let ra: Ptr<RandomAccessIterator<i32>> = ({
        (*a.borrow_mut()).iter_add_assign(-3_isize);
        a.as_pointer()
    });
    assert!(
        ({ (ra).clone() } == { (a.as_pointer()) })
            && ((({ (*a.borrow()).iter_deref() }).read()) == 20)
    );
    let rb: Ptr<RandomAccessIterator<i32>> = {
        (*a.borrow_mut()).iter_inc();
        a.as_pointer()
    };
    assert!(
        ({ (rb).clone() } == { (a.as_pointer()) })
            && ((({ (*a.borrow()).iter_deref() }).read()) == 30)
    );
    let rc: Ptr<RandomAccessIterator<i32>> = {
        (*a.borrow_mut()).iter_dec();
        a.as_pointer()
    };
    assert!(
        ({ (rc).clone() } == { (a.as_pointer()) })
            && ((({ (*a.borrow()).iter_deref() }).read()) == 20)
    );
    let rd: Ptr<RandomAccessIterator<i32>> = ({
        (*a.borrow_mut()).iter_add_assign(2_isize);
        a.as_pointer()
    });
    assert!(
        ({ (rd).clone() } == { (a.as_pointer()) })
            && ((({ (*a.borrow()).iter_deref() }).read()) == 40)
    );
    let b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (w.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )));
    let mut x: i32 = (({
        (*{
            (*b.borrow_mut()).iter_inc();
            b.as_pointer()
        }
        .upgrade()
        .deref())
        .iter_deref()
    })
    .read());
    assert!((x == 20));
    let k: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        (*{
            (*b.borrow_mut()).iter_inc();
            b.as_pointer()
        }
        .upgrade()
        .deref())
        .clone(),
    ));
    {
        (*k.borrow_mut()).iter_inc();
    };
    assert!(
        ((({ (*k.borrow()).iter_deref() }).read()) == 40)
            && ((({ (*b.borrow()).iter_deref() }).read()) == 30)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
