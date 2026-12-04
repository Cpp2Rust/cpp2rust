extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut source: (Option<Box<i32>>, i32) =
        (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))), 2);
    let mut target: (Option<Box<i32>>, i32) = (
        cpp_move_unsafe!(&mut source.0),
        cpp_move_unsafe!(&mut source.1),
    );
    assert!(
        ((*target
            .0
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (1))
    );
    assert!(((target.1) == (2)));
    assert!(source.0.is_none());
    assert!(((source.1) == (2)));
}
pub unsafe fn test_1() {
    let mut owner: Option<Box<i32>> = Some(Box::from_raw((Box::leak(Box::new(3)) as *mut i32)));
    let mut moved: (Option<Box<i32>>, i32) = (cpp_move_unsafe!(&mut owner), 1);
    assert!(
        (owner
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null()
    );
    assert!(
        ((*moved
            .0
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (3))
    );
    assert!(((moved.1) == (1)));
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abc".as_ptr(),
        (0..).take_while(|&i| *c"abc".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    let mut moved_text: (Vec<libc::c_char>, i32) = (std::mem::replace(&mut *&mut text, vec![0]), 2);
    assert!(
        moved_text.0 == {
            std::slice::from_raw_parts(
                c"abc".as_ptr(),
                (0..).take_while(|&i| *c"abc".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
    let values: Vec<i32> = Vec::from_fn(2_usize, |_| copy_constructed_unsafe(&mut 7));
    let mut copied: (Vec<i32>, i32) = ((values).clone(), 3);
    assert!(((values.len()) == (2_usize)));
    assert!(((copied.0.len()) == (2_usize)) && ((copied.0[(1_usize)]) == (7)));
    let mut referent: i32 = 5;
    let mut bound: (LvalueRefUnsafe<Const<i32>>, libc::c_char) =
        (LvalueRefUnsafe::bind(&mut referent), ('c' as libc::c_char));
    referent = 6;
    assert!(((*(bound.0.as_ptr() as *const i32)) == (6)));
    assert!(((bound.0.as_ptr() as *const i32) == ((&mut referent as *mut i32).cast_const())));
    assert!((((bound.1) as i32) == (('c' as libc::c_char) as i32)));
}
pub unsafe fn test_2() {
    let mut source: (i32, Option<Box<i32>>) = (
        0,
        Some(Box::from_raw((Box::leak(Box::new(81)) as *mut i32))),
    );
    let mut original: *mut i32 = source
        .1
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    let mut converted: (i64, Option<Box<i32>>) = {
        object_unsafe!(__first, i64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (RvalueRefUnsafe::<i32>::bind(&raw mut source.0),)
        ));
        object_unsafe!(__second, Option<Box<i32>>, |__this| {
            ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<Option<Box<i32>>>::bind(&raw mut source.1),),
            )
        });
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0) == (0_i64)));
    assert!(
        ((converted
            .1
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*converted
            .1
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (81))
    );
    assert!(
        (source
            .1
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null()
    );
}
pub unsafe fn test_3() {
    let mut source: (i32, Option<Box<i32>>) =
        (4, Some(Box::from_raw((Box::leak(Box::new(9)) as *mut i32))));
    let mut original: *mut i32 = source
        .1
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    let mut target: (i64, Option<Box<i32>>) = (0_i64, None);
    {
        object_unsafe!(__first, i64, |__this| ConvertibleToUnsafe::convert(
            RvalueRefUnsafe::<i32>::bind(&raw mut source.0),
            __this
        ));
        object_unsafe!(__second, Option<Box<i32>>, |__this| {
            ConvertibleToUnsafe::convert(
                RvalueRefUnsafe::<Option<Box<i32>>>::bind(&raw mut source.1),
                __this,
            )
        });
        MoveAssignableUnsafe::move_assign(
            &raw mut target.0,
            RvalueRefUnsafe::<i64>::bind(&raw mut __first),
        );
        MoveAssignableUnsafe::move_assign(
            &raw mut target.1,
            RvalueRefUnsafe::<Option<Box<i32>>>::bind(&raw mut __second),
        );
    };
    assert!(((target.0) == (4_i64)));
    assert!(
        ((target
            .1
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*target
            .1
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (9))
    );
    assert!(
        (source
            .1
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null()
    );
}
pub unsafe fn test_4() {
    let mut a: (i32, i32) = (1, 2);
    let mut b: (i32, i32) = (1, 3);
    let mut c: (i32, i32) = (2, 0);
    assert!(
        !(ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(&a.0),
                LvalueRefUnsafe::<Const<i32>>::bind(&b.0),
            )
        ) && ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(&a.1),
                LvalueRefUnsafe::<Const<i32>>::bind(&b.1),
            ),
        ))
    );
    assert!(
        !(!(ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(&a.0),
                LvalueRefUnsafe::<Const<i32>>::bind(&a.0),
            )
        ) && ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(&a.1),
                LvalueRefUnsafe::<Const<i32>>::bind(&a.1),
            ),
        )))
    );
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
        )
    ));
    assert!(
        !(ConvertibleToUnsafe::<bool>::convert_value(
            <(i32, i32) as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
            )
        ))
    );
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&c),
        )
    ));
    assert!(!ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
        )
    ));
    assert!(
        !(!ConvertibleToUnsafe::<bool>::convert_value(
            <(i32, i32) as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&c),
            )
        ))
    );
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&c),
        )
    ));
    assert!(
        !(ConvertibleToUnsafe::<bool>::convert_value(
            <(i32, i32) as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
            )
        ))
    );
    assert!(!ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&c),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
        )
    ));
    assert!(
        !(!ConvertibleToUnsafe::<bool>::convert_value(
            <(i32, i32) as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
                LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
            )
        ))
    );
    let mut ordered: bool = (ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&a),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
        ),
    )) && (ConvertibleToUnsafe::<bool>::convert_value(
        <(i32, i32) as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&b),
            LvalueRefUnsafe::<Const<(i32, i32)>>::bind(&c),
        ),
    ));
    assert!(ordered);
}
pub unsafe fn test_5() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut to_x: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut x), 0);
    let mut to_y: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut y), 5);
    {
        assign_unsafe!(to_x.0 = (*&mut to_y).0);
        assign_unsafe!(to_x.1 = (*&mut to_y).1);
    };
    assert!(((x) == (2)));
    assert!(((to_x.0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    assert!(((to_x.1) == (5)));
    y = 9;
    assert!(((*(to_x.0.as_ptr() as *mut i32)) == (2)));
    let mut u: i32 = 1;
    let mut v: i32 = 2;
    let mut at_u: (*mut i32, i32) = ((&mut u as *mut i32), 0);
    let mut at_v: (*mut i32, i32) = ((&mut v as *mut i32), 5);
    {
        assign_unsafe!(at_u.0 = (*&mut at_v).0);
        assign_unsafe!(at_u.1 = (*&mut at_v).1);
    };
    assert!(((u) == (1)));
    assert!(((at_u.0) == (&mut v as *mut i32)));
}
pub unsafe fn test_6() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut to_x: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut x), 0);
    let mut to_y: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut y), 5);
    {
        assign_unsafe!(to_x.0 = RvalueRefUnsafe(to_y.0));
        assign_unsafe!(to_x.1 = RvalueRefUnsafe(to_y.1));
    };
    assert!(((x) == (2)));
    assert!(((y) == (2)));
    assert!(((to_x.0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
}
pub unsafe fn test_7() {
    let mut x: i32 = 4;
    let mut y: i32 = 4;
    let mut to_x: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut x), 0);
    let mut to_y: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut y), 0);
    assert!(
        ConvertibleToUnsafe::<bool>::convert_value(
            <LvalueRefUnsafe<i32> as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<LvalueRefUnsafe<i32>>>::bind(&to_x.0),
                LvalueRefUnsafe::<Const<LvalueRefUnsafe<i32>>>::bind(&to_y.0),
            )
        ) && ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(&to_x.1),
                LvalueRefUnsafe::<Const<i32>>::bind(&to_y.1),
            ),
        )
    );
    y = 5;
    assert!(
        !(ConvertibleToUnsafe::<bool>::convert_value(
            <LvalueRefUnsafe<i32> as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<LvalueRefUnsafe<i32>>>::bind(&to_x.0),
                LvalueRefUnsafe::<Const<LvalueRefUnsafe<i32>>>::bind(&to_y.0),
            )
        ) && ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(&to_x.1),
                LvalueRefUnsafe::<Const<i32>>::bind(&to_y.1),
            ),
        ))
    );
}
pub unsafe fn test_8() {
    let mut x: i32 = 1;
    let mut to_x: (LvalueRefUnsafe<i32>, i32) = (LvalueRefUnsafe::bind(&mut x), 0);
    (*((*to_x.get_mut::<0>()).as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    *to_x.get_mut::<1>() = 3;
    assert!(((to_x.1) == (3)));
}
pub unsafe fn test_9() {
    let mut x: i32 = 1;
    let mut read_only: (LvalueRefUnsafe<Const<i32>>, i32) = (LvalueRefUnsafe::bind(&mut x), 0);
    x = 5;
    assert!(((*(read_only.0.as_ptr() as *const i32)) == (5)));
    assert!(((read_only.0.as_ptr() as *const i32) == ((&mut x as *mut i32).cast_const())));
}
pub unsafe fn test_10() {
    let mut x: i32 = 2;
    let mut owned: (RvalueRefUnsafe<i32>, i32) = (RvalueRefUnsafe::bind(&mut x), 0);
    (*(owned.0.as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    assert!(((owned.0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut to_a: (RvalueRefUnsafe<i32>, i32) = (RvalueRefUnsafe::bind(&mut a), 0);
    let mut to_b: (RvalueRefUnsafe<i32>, i32) = (RvalueRefUnsafe::bind(&mut b), 0);
    {
        assign_unsafe!(to_a.0 = RvalueRefUnsafe(to_b.0));
        assign_unsafe!(to_a.1 = RvalueRefUnsafe(to_b.1));
    };
    assert!(((a) == (2)));
    assert!(((to_a.0.as_ptr() as *mut i32) == (&mut a as *mut i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    (unsafe { test_4() });
    (unsafe { test_5() });
    (unsafe { test_6() });
    (unsafe { test_7() });
    (unsafe { test_8() });
    (unsafe { test_9() });
    (unsafe { test_10() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
