extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let source: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(Ptr::alloc(1).to_owned_opt())),
        Rc::new(RefCell::new(2)),
    )));
    let target: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(cpp_move!((*source.borrow()).0.as_pointer()))),
        Rc::new(RefCell::new(cpp_move!((*source.borrow()).1.as_pointer()))),
    )));
    assert!(((({ (*(*target.borrow()).0.borrow()).as_pointer() }).read()) == 1));
    assert!(({ ((*(*target.borrow()).1.borrow()) == 2) }));
    assert!(({ (*(*source.borrow()).0.borrow()).is_none() }));
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
}
pub fn test_1() {
    let owner: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Ptr::alloc(3).to_owned_opt()));
    let moved: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(cpp_move!(owner.as_pointer()))),
        Rc::new(RefCell::new(1)),
    )));
    assert!(({ (*owner.borrow()).as_pointer() }).is_null());
    assert!(((({ (*(*moved.borrow()).0.borrow()).as_pointer() }).read()) == 3));
    assert!(({ ((*(*moved.borrow()).1.borrow()) == 1) }));
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"abc").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let moved_text: Value<(Value<Vec<i8>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            text.as_pointer()
                .with_mut(|__v| std::mem::replace(__v, vec![0])),
        )),
        Rc::new(RefCell::new(2)),
    )));
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"abc").with_c_str(|__s| {
                (*(*moved_text.borrow()).0.borrow())
                    [..(*(*moved_text.borrow()).0.borrow()).len().saturating_sub(1)]
                    == *__s
            })
        })
    );
    let mut values: Vec<i32> = (0..2_usize)
        .map(|_| copy_constructed(Rc::new(RefCell::new(7)).as_pointer().clone()))
        .collect();
    let copied: Value<(Value<Vec<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((values).clone())),
        Rc::new(RefCell::new(3)),
    )));
    assert!((values.len() == 2_usize));
    assert!(
        ({
            ((*(*copied.borrow()).0.borrow()).len() == 2_usize)
                && ((elem!((*copied.borrow()).0.decay(), 1_usize).read()) == 7)
        })
    );
    let referent: Value<i32> = Rc::new(RefCell::new(5));
    let bound: Value<(Value<LvalueRef<Const<i32>>>, Value<i8>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(referent.as_pointer()))),
        Rc::new(RefCell::new(('c' as i8))),
    )));
    (*referent.borrow_mut()) = 6;
    assert!(({ (((*bound.borrow()).0.borrow().as_pointer().read()) == 6) }));
    assert!(
        ({
            ({ ((*bound.borrow()).0.borrow().as_pointer()).clone() } == { (referent.as_pointer()) })
        })
    );
    assert!(({ (((*(*bound.borrow()).1.borrow()) as i32) == (('c' as i8) as i32)) }));
}
pub fn test_2() {
    let source: Value<(Value<i32>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(0)),
        Rc::new(RefCell::new(Ptr::alloc(81).to_owned_opt())),
    )));
    let mut original: Ptr<i32> = ({ (*(*source.borrow()).1.borrow()).as_pointer() });
    let converted: Value<(Value<i64>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new({
        object!(__first, i64, |__this| ConstructibleFrom::construct(
            __this,
            (RvalueRef::<i32>::bind((*source.borrow()).0.as_pointer()),)
        ));
        object!(__second, Option<Value<i32>>, |__this| {
            ConstructibleFrom::construct(
                __this,
                (RvalueRef::<Option<Value<i32>>>::bind(
                    (*source.borrow()).1.as_pointer(),
                ),),
            )
        });
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ ((*(*converted.borrow()).0.borrow()) == 0_i64) }));
    assert!(({ ({ (*(*converted.borrow()).1.borrow()).as_pointer() }) } == { (original).clone() }));
    assert!(((({ (*(*converted.borrow()).1.borrow()).as_pointer() }).read()) == 81));
    assert!(({ (*(*source.borrow()).1.borrow()).as_pointer() }).is_null());
}
pub fn test_3() {
    let source: Value<(Value<i32>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(4)),
        Rc::new(RefCell::new(Ptr::alloc(9).to_owned_opt())),
    )));
    let mut original: Ptr<i32> = ({ (*(*source.borrow()).1.borrow()).as_pointer() });
    let target: Value<(Value<i64>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(0_i64)),
        Rc::new(RefCell::new(None)),
    )));
    {
        object!(__first, i64, |__this| ConvertibleTo::convert(
            RvalueRef::<i32>::bind((*source.borrow()).0.as_pointer()),
            __this
        ));
        object!(__second, Option<Value<i32>>, |__this| {
            ConvertibleTo::convert(
                RvalueRef::<Option<Value<i32>>>::bind((*source.borrow()).1.as_pointer()),
                __this,
            )
        });
        MoveAssignable::move_assign(
            (*target.borrow()).0.as_pointer(),
            RvalueRef::<i64>::bind(__first.as_pointer()),
        );
        MoveAssignable::move_assign(
            (*target.borrow()).1.as_pointer(),
            RvalueRef::<Option<Value<i32>>>::bind(__second.as_pointer()),
        );
    };
    assert!(({ ((*(*target.borrow()).0.borrow()) == 4_i64) }));
    assert!(({ ({ (*(*target.borrow()).1.borrow()).as_pointer() }) } == { (original).clone() }));
    assert!(((({ (*(*target.borrow()).1.borrow()).as_pointer() }).read()) == 9));
    assert!(({ (*(*source.borrow()).1.borrow()).as_pointer() }).is_null());
}
pub fn test_4() {
    let a: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let b: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(3)),
    )));
    let c: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(2)),
        Rc::new(RefCell::new(0)),
    )));
    assert!(
        !(ConvertibleTo::<bool>::convert_value(<i32 as WeaklyEqualityComparableWith>::equal(
            LvalueRef::<Const<i32>>::bind((*a.borrow()).0.as_pointer()),
            LvalueRef::<Const<i32>>::bind((*b.borrow()).0.as_pointer()),
        )) && ConvertibleTo::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWith>::equal(
                LvalueRef::<Const<i32>>::bind((*a.borrow()).1.as_pointer()),
                LvalueRef::<Const<i32>>::bind((*b.borrow()).1.as_pointer()),
            )
        ))
    );
    assert!(
        ({
            !(!(ConvertibleTo::<bool>::convert_value(
                <i32 as WeaklyEqualityComparableWith>::equal(
                    LvalueRef::<Const<i32>>::bind((*a.borrow()).0.as_pointer()),
                    LvalueRef::<Const<i32>>::bind((*a.borrow()).0.as_pointer()),
                ),
            ) && ConvertibleTo::<bool>::convert_value(
                <i32 as WeaklyEqualityComparableWith>::equal(
                    LvalueRef::<Const<i32>>::bind((*a.borrow()).1.as_pointer()),
                    LvalueRef::<Const<i32>>::bind((*a.borrow()).1.as_pointer()),
                ),
            )))
        })
    );
    assert!(ConvertibleTo::<bool>::convert_value(<(
        Value<i32>,
        Value<i32>
    ) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
    )));
    assert!(
        !(ConvertibleTo::<bool>::convert_value(
            <(Value<i32>, Value<i32>) as LessThanComparable>::less(
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
            )
        ))
    );
    assert!(ConvertibleTo::<bool>::convert_value(<(
        Value<i32>,
        Value<i32>
    ) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(c.as_pointer()),
    )));
    assert!(!ConvertibleTo::<bool>::convert_value(<(
        Value<i32>,
        Value<i32>
    ) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
    )));
    assert!(
        !(!ConvertibleTo::<bool>::convert_value(
            <(Value<i32>, Value<i32>) as LessThanComparable>::less(
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(c.as_pointer()),
            )
        ))
    );
    assert!(ConvertibleTo::<bool>::convert_value(<(
        Value<i32>,
        Value<i32>
    ) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(c.as_pointer()),
    )));
    assert!(
        !(ConvertibleTo::<bool>::convert_value(
            <(Value<i32>, Value<i32>) as LessThanComparable>::less(
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
            )
        ))
    );
    assert!(!ConvertibleTo::<bool>::convert_value(<(
        Value<i32>,
        Value<i32>
    ) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(c.as_pointer()),
        LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
    )));
    assert!(
        !(!ConvertibleTo::<bool>::convert_value(
            <(Value<i32>, Value<i32>) as LessThanComparable>::less(
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
                LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
            )
        ))
    );
    let mut ordered: bool = (ConvertibleTo::<bool>::convert_value(
        <(Value<i32>, Value<i32>) as LessThanComparable>::less(
            LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(a.as_pointer()),
            LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
        ),
    )) && (ConvertibleTo::<bool>::convert_value(
        <(Value<i32>, Value<i32>) as LessThanComparable>::less(
            LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(b.as_pointer()),
            LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(c.as_pointer()),
        ),
    ));
    assert!(ordered);
}
pub fn test_5() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(x.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(y.as_pointer()))),
        Rc::new(RefCell::new(5)),
    )));
    {
        assign!((*to_x.borrow()).0 = (*to_y.borrow()).0);
        assign!((*to_x.borrow()).1 = (*to_y.borrow()).1);
    };
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ({ ((*to_x.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) }));
    assert!(({ ((*(*to_x.borrow()).1.borrow()) == 5) }));
    (*y.borrow_mut()) = 9;
    assert!(({ (((*to_x.borrow()).0.borrow().as_pointer().read()) == 2) }));
    let u: Value<i32> = Rc::new(RefCell::new(1));
    let v: Value<i32> = Rc::new(RefCell::new(2));
    let at_u: Value<(Value<Ptr<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((u.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    let at_v: Value<(Value<Ptr<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((v.as_pointer()))),
        Rc::new(RefCell::new(5)),
    )));
    {
        assign!((*at_u.borrow()).0 = (*at_v.borrow()).0);
        assign!((*at_u.borrow()).1 = (*at_v.borrow()).1);
    };
    assert!(({ ((*u.borrow()) == 1) }));
    assert!(({ ({ (*(*at_u.borrow()).0.borrow()).clone() } == { (v.as_pointer()) }) }));
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(x.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(y.as_pointer()))),
        Rc::new(RefCell::new(5)),
    )));
    {
        assign!((*to_x.borrow()).0 = RvalueRef((*to_y.borrow()).0));
        assign!((*to_x.borrow()).1 = RvalueRef((*to_y.borrow()).1));
    };
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(({ ({ ((*to_x.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) }));
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    let y: Value<i32> = Rc::new(RefCell::new(4));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(x.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(y.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    assert!(
        ({
            ConvertibleTo::<bool>::convert_value(
                <LvalueRef<i32> as WeaklyEqualityComparableWith>::equal(
                    LvalueRef::<Const<LvalueRef<i32>>>::bind((*to_x.borrow()).0.as_pointer()),
                    LvalueRef::<Const<LvalueRef<i32>>>::bind((*to_y.borrow()).0.as_pointer()),
                ),
            ) && ConvertibleTo::<bool>::convert_value(<i32 as WeaklyEqualityComparableWith>::equal(
                LvalueRef::<Const<i32>>::bind((*to_x.borrow()).1.as_pointer()),
                LvalueRef::<Const<i32>>::bind((*to_y.borrow()).1.as_pointer()),
            ))
        })
    );
    (*y.borrow_mut()) = 5;
    assert!(
        !(ConvertibleTo::<bool>::convert_value(
            <LvalueRef<i32> as WeaklyEqualityComparableWith>::equal(
                LvalueRef::<Const<LvalueRef<i32>>>::bind((*to_x.borrow()).0.as_pointer()),
                LvalueRef::<Const<LvalueRef<i32>>>::bind((*to_y.borrow()).0.as_pointer()),
            )
        ) && ConvertibleTo::<bool>::convert_value(<i32 as WeaklyEqualityComparableWith>::equal(
            LvalueRef::<Const<i32>>::bind((*to_x.borrow()).1.as_pointer()),
            LvalueRef::<Const<i32>>::bind((*to_y.borrow()).1.as_pointer()),
        )))
    );
}
pub fn test_8() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(x.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    ({ (*to_x.borrow()).get_value::<0>().as_pointer() })
        .with(|__r| __r.as_pointer())
        .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    ({ (*to_x.borrow()).get_value::<1>().as_pointer() }).write(3);
    assert!(({ ((*(*to_x.borrow()).1.borrow()) == 3) }));
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let read_only: Value<(Value<LvalueRef<Const<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(LvalueRef::bind(x.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    (*x.borrow_mut()) = 5;
    assert!(({ (((*read_only.borrow()).0.borrow().as_pointer().read()) == 5) }));
    assert!(
        ({ ({ ((*read_only.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) })
    );
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(2));
    let owned: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(RvalueRef::bind(x.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    (*owned.borrow()).0.borrow().as_pointer().write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    assert!(
        ({ ({ ((*owned.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) })
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let to_a: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(RvalueRef::bind(a.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    let to_b: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(RvalueRef::bind(b.as_pointer()))),
        Rc::new(RefCell::new(0)),
    )));
    {
        assign!((*to_a.borrow()).0 = RvalueRef((*to_b.borrow()).0));
        assign!((*to_a.borrow()).1 = RvalueRef((*to_b.borrow()).1));
    };
    assert!(({ ((*a.borrow()) == 2) }));
    assert!(({ ({ ((*to_a.borrow()).0.borrow().as_pointer()).clone() } == { (a.as_pointer()) }) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    ({ test_10() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
