#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_1(x: LvalueRef<u32>) {
    let x = (x.as_ptr() as *mut u32);
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_2(x: LvalueRef<i32>) {
    let x = (x.as_ptr() as *mut i32);
    (*x).postfix_inc();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe { Point { x: 0, y: 0 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: Map<i16, (i16, u32)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    (*(((m).subscript_move((&mut (0_i16)), || 0_u32)).as_ptr() as *mut u32)) = 1_u32;
    (*(((m).subscript_move((&mut (1_i16)), || 0_u32)).as_ptr() as *mut u32)) = 2_u32;
    (*(((m).subscript_move((&mut (2_i16)), || 0_u32)).as_ptr() as *mut u32)) = 3_u32;
    assert!((((m).len()) == (3_usize)));
    assert!((((m).subscript_move((&mut (0_i16)), || 0_u32).read()) == (1_u32)));
    assert!((((m).subscript_move((&mut (1_i16)), || 0_u32).read()) == (2_u32)));
    assert!((((m).subscript_move((&mut (2_i16)), || 0_u32).read()) == (3_u32)));
    let mut x: i32 = 4;
    (*(((m).subscript_move((&mut (1_i16)), || 0_u32)).as_ptr() as *mut u32)) = (x as u32);
    assert!((((m).len()) == (3_usize)));
    assert!((((m).subscript_move((&mut (0_i16)), || 0_u32).read()) == (1_u32)));
    assert!((((m).subscript_move((&mut (1_i16)), || 0_u32).read()) == (4_u32)));
    assert!((((m).subscript_move((&mut (2_i16)), || 0_u32).read()) == (3_u32)));
    foo_0(((m).subscript_move((&mut (0_i16)), || 0_u32).read()));
    assert!((((m).subscript_move((&mut (0_i16)), || 0_u32).read()) == (1_u32)));
    bar_1(LvalueRef::bind(
        &mut (*(((m).subscript_move((&mut (2_i16)), || 0_u32)).as_ptr() as *mut u32)),
    ));
    assert!((((m).subscript_move((&mut (2_i16)), || 0_u32).read()) == (4_u32)));
    (*(((m).subscript_move((&mut (0_i16)), || 0_u32)).as_ptr() as *mut u32)) =
        ((m).subscript_move((&mut (0_i16)), || 0_u32).read())
            .wrapping_add(((m).subscript_move((&mut (2_i16)), || 0_u32).read()));
    assert!((((m).subscript_move((&mut (0_i16)), || 0_u32).read()) == (5_u32)));
    let mut end: BidirectionalIterator<(i16, u32)> = (m).end();
    let mut it: BidirectionalIterator<(i16, u32)> = (m).find(&(1_i16));
    object!(const_it, (BidirectionalIterator<(i16, u32)>), |const_it| {
        Constructor::construct(
            (const_it),
            ((&mut ((m).find(&(10_i16)))).bind_lvalue_const(),),
        )
    });
    let mut x1: u32 = if Cpp17EqualityComparable::is_equal(
        (&mut it).bind_lvalue_const(),
        (&mut end).bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = if {
        temporary!(__tmp_0: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            (temporary!(
                __tmp_0,
                Constructor::construct((&raw mut __tmp_0), ((&mut end).bind_lvalue_const(),))
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const u32))
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if Cpp17EqualityComparable::is_equal(
        (&mut it).bind_lvalue_const(),
        (&mut ((m).end())).bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if {
        temporary!(__tmp_1: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    (&raw mut __tmp_1),
                    ((&mut ((m).end())).bind_lvalue_const(),)
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const u32))
    };
    assert!(((x4) == (0_u32)));
    (*(((m).subscript_move((&mut (4_i16)), || 0_u32)).as_ptr() as *mut u32)) = 5_u32;
    let mut it4: BidirectionalIterator<(i16, u32)> = (m).find(&(4_i16));
    let mut p: *mut u32 =
        (&mut (*(((&raw const (*(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32)) as *mut u32);
    let mut x5: u32 = (*p);
    assert!((((m).subscript_move((&mut (4_i16)), || 0_u32).read()) == (5_u32)));
    assert!(
        ((*(((&raw const (*(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
            == (5_u32))
    );
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    assert!((((m).subscript_move((&mut (4_i16)), || 0_u32).read()) == (6_u32)));
    assert!(
        ((*(((&raw const (*(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
            == (6_u32))
    );
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(
        const_it4,
        (BidirectionalIterator<(i16, u32)>),
        |const_it4| Constructor::construct(
            (const_it4),
            ((&mut ((m).find(&(4_i16)))).bind_lvalue_const(),)
        )
    );
    assert!(
        ((*(((&raw const (*(((Indirection::indirection((&mut const_it4).bind_lvalue_const()))
            .as_ptr() as *const (i16, u32)) as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const u32))
            == (6_u32))
    );
    let r: *mut Map<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut ((m).find(&(4_i16)))).bind_lvalue_const(),
            (&mut ((m).end())).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_2: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        (*r).erase(
            &*(temporary!(
                __tmp_2,
                Constructor::construct((&raw mut __tmp_2), ((&mut it4).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr(),
        )
    };
    assert!((((*r).len()) == (3_usize)));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut ((m).find(&(4_i16)))).bind_lvalue_const(),
            (&mut ((m).end())).bind_lvalue_const()
        ))
    );
    (*(((m).subscript_move((&mut (7_i16)), || 0_u32)).as_ptr() as *mut u32)) = 7_u32;
    (*(((m).subscript_move((&mut (8_i16)), || 0_u32)).as_ptr() as *mut u32)) = 8_u32;
    (*(((m).subscript_move((&mut (9_i16)), || 0_u32)).as_ptr() as *mut u32)) = 9_u32;
    assert!((((*r).len()) == (6_usize)));
    assert!((((m).erase_key(&(10_i16))) == (0_usize)));
    let mut key9: i32 = 9;
    assert!((((m).erase_key(&(key9 as i16))) == (1_usize)));
    assert!((((*r).len()) == (5_usize)));
    object!(cit, (BidirectionalIterator<(i16, u32)>), |cit| {
        Constructor::construct((cit), ((&mut ((m).find(&(7_i16)))).bind_lvalue_const(),))
    });
    let mut next: BidirectionalIterator<(i16, u32)> = {
        temporary!(__tmp_3: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        (m).erase(
            &*(temporary!(
                __tmp_3,
                Constructor::construct((&raw mut __tmp_3), ((&mut cit).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr(),
        )
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut next).bind_lvalue_const(),
            (&mut ((m).find(&(8_i16)))).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_4: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut next).bind_lvalue(),
            (&mut ((m).erase(
                &*(temporary!(
                    __tmp_4,
                    Constructor::construct((&raw mut __tmp_4), ((&mut next).bind_lvalue_const(),))
                ))
                .bind_parameter_object()
                .as_ptr(),
            )))
                .bind_rvalue(),
        )
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut next).bind_lvalue_const(),
            (&mut ((m).end())).bind_lvalue_const()
        ))
    );
    assert!((((*r).len()) == (3_usize)));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut ((m).find(&(8_i16)))).bind_lvalue_const(),
            (&mut ((m).end())).bind_lvalue_const()
        ))
    );
    let mut other_map: Map<(i32, i64), ((i32, i64), f64)> = Map::new();
    let _dtor_other_map = DestroyGuard::new(&raw mut other_map);
    assert!((((other_map).len()) == (0_usize)));
    let mut key0: (i32, i64) = ((1), (1 as i64));
    let mut value: f64 = 2_f64;
    (*(((other_map).subscript(&(key0), || 0_f64)).as_ptr() as *mut f64)) = value;
    value = ((other_map).subscript(&(key0), || 0_f64).read());
    assert!((((other_map).len()) == (1_usize)));
    assert!((((other_map).subscript(&(key0), || 0_f64).read()) == (value)));
    assert!((((m).len()) == (3_usize)));
    let mut k: i32 = 0;
    assert!(
        (((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1)
            .bind_lvalue()
            .read())
            == (5_u32))
    );
    k.prefix_inc();
    assert!(
        (((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1)
            .bind_lvalue()
            .read())
            == (4_u32))
    );
    k.prefix_inc();
    assert!(
        (((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1)
            .bind_lvalue()
            .read())
            == (4_u32))
    );
    let mut m2: Map<i32, (i32, bool)> = Map::new();
    let _dtor_m2 = DestroyGuard::new(&raw mut m2);
    assert!((((m2).len()) == (0_usize)));
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes),
        ()
    ));
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut indexes).bind_lvalue_const()))) {
            'for_body: {
                (*(((m2).subscript(
                    &(*((CxxVector::element((&mut indexes).bind_lvalue(), (i as usize))).as_ptr()
                        as *mut i32)),
                    || false,
                ))
                .as_ptr() as *mut bool)) = ((i).wrapping_rem(2_u32) != 0);
            }
            i.prefix_inc();
        }
    }
    assert!((((m2).len()) == (CxxVector::size((&mut indexes).bind_lvalue_const()))));
    let mut last: i32 = -1_i32;
    {
        let mut __begin1: BidirectionalIterator<(i32, bool)> = (m2).begin();
        let mut __end1: BidirectionalIterator<(i32, bool)> = (m2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let pair: *mut (i32, bool) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, bool)));
            assert!(
                ((*(((&raw const (*(pair as *const (i32, bool))).0).bind_lvalue_const()).as_ptr()
                    as *const i32))
                    > (last))
            );
            assert!(
                (((*(((&raw const (*(pair as *const (i32, bool))).1).bind_lvalue_const()).as_ptr()
                    as *mut bool)) as i32)
                    == ((*(((&raw const (*(pair as *const (i32, bool))).0).bind_lvalue_const())
                        .as_ptr() as *const i32))
                        % (2)))
            );
            last = (*(((&raw const (*(pair as *const (i32, bool))).0).bind_lvalue_const()).as_ptr()
                as *const i32));
        }
    }
    let mut m3: Map<i32, (i32, i32)> = Map::new();
    let _dtor_m3 = DestroyGuard::new(&raw mut m3);
    let mut inserted: (BidirectionalIterator<(i32, i32)>, bool) =
        (m3).emplace(map_emplace_constructed::<
            (i32, i32),
            CxxAllocator<(i32, i32)>,
            _,
            _,
        >((
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (2)),
        )));
    assert!(
        ((*(((&raw const (*(&mut inserted as *const (BidirectionalIterator<(i32, i32)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)) as bool)
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut inserted
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (2))
    );
    let mut not_inserted: (BidirectionalIterator<(i32, i32)>, bool) =
        (m3).emplace(map_emplace_constructed::<
            (i32, i32),
            CxxAllocator<(i32, i32)>,
            _,
            _,
        >((
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (3)),
        )));
    assert!(
        (!(*(((&raw const (*(&mut not_inserted
            as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)))
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut not_inserted
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (2))
    );
    (m3).emplace(map_emplace_constructed::<
        (i32, i32),
        CxxAllocator<(i32, i32)>,
        _,
        _,
    >((<RvalueRef<(i32, i32)>>::bind(&mut (((4), (5)))),)));
    assert!((((m3).len()) == (2_usize)));
    assert!((((m3).subscript_move((&mut (1)), || 0_i32).read()) == (2)));
    assert!((((m3).subscript_move((&mut (4)), || 0_i32).read()) == (5)));
    object!(hinted, (BidirectionalIterator<(i32, i32)>), |hinted| {
        temporary!(__tmp_5: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        {
            let _ = (temporary!(
                __tmp_5,
                Constructor::construct(
                    (&raw mut __tmp_5),
                    ((&mut ((m3).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            (hinted).write(
                (m3).emplace(map_emplace_constructed::<
                    (i32, i32),
                    CxxAllocator<(i32, i32)>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_6 = 6)),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_7 = 7)),
                )))
                .0,
            )
        }
    });
    assert!(
        ((*(((&raw const (*(Indirection::indirection((&mut hinted).bind_lvalue_const()).as_ptr()
            as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (7))
    );
    let mut key1: i32 = 1;
    let mut tried: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = 9;
        (m3).try_emplace((key1), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
        })
    };
    assert!(
        (!(*(((&raw const (*(&mut tried as *const (BidirectionalIterator<(i32, i32)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)))
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut tried
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (2))
    );
    let mut key8: i32 = 8;
    let mut tried_new: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = 9;
        (m3).try_emplace((key8), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
        })
    };
    assert!(
        ((*(((&raw const (*(&mut tried_new as *const (BidirectionalIterator<(i32, i32)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)) as bool)
    );
    assert!((((m3).subscript_move((&mut (8)), || 0_i32).read()) == (9)));
    assert!((((m3).len()) == (4_usize)));
    let mut points: Map<i32, (i32, Point)> = Map::new();
    let _dtor_points = DestroyGuard::new(&raw mut points);
    let mut point_new: (BidirectionalIterator<(i32, Point)>, bool) = {
        let __args = {
            let mut __v: Point = ZeroInitialization::zero_init();
            Point::constructor_2(&raw mut __v, 3, 4);
            __v
        };
        (points).try_emplace((key1), || {
            map_emplace_constructed::<Point, CxxAllocator<(i32, Point)>, _, _>(__args)
        })
    };
    assert!(
        ((*(((&raw const (*(&mut point_new as *const (BidirectionalIterator<(i32, Point)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)) as bool)
    );
    assert!(
        (((*(((points).subscript_move((&mut (1)), || <Point>::default_constructed())).as_ptr()
            as *mut Point))
            .x)
            == (3))
    );
    assert!(
        (((*(((points).subscript_move((&mut (1)), || <Point>::default_constructed())).as_ptr()
            as *mut Point))
            .y)
            == (4))
    );
    {
        temporary!(__tmp_8: Point = ZeroInitialization::zero_init());
        (points).emplace(map_emplace_constructed::<
            (i32, Point),
            CxxAllocator<(i32, Point)>,
            _,
            _,
        >((
            <LvalueRef<i32>>::bind(&mut key8),
            <RvalueRef<Point>>::bind(temporary!(
                __tmp_8,
                Point::constructor_2(&raw mut __tmp_8, 5, 6)
            )),
        )))
    };
    assert!(
        (((*(((points).subscript_move((&mut (8)), || <Point>::default_constructed())).as_ptr()
            as *mut Point))
            .x)
            == (5))
    );
    assert!(
        (((*(((points).subscript_move((&mut (8)), || <Point>::default_constructed())).as_ptr()
            as *mut Point))
            .y)
            == (6))
    );
    assert!((((points).len()) == (2_usize)));
    let mut mi: BidirectionalIterator<(i32, i32)> = (m3).begin();
    let mr: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*((PrefixIncrement::prefix_increment((&mut mi).bind_lvalue())).as_ptr()
            as *mut BidirectionalIterator<(i32, i32)>));
    assert!((( ( ( ( mr ) ) == ( ( & mut mi as *mut BidirectionalIterator<(i32, i32)> ) ) ) ) && ( ( ( ( * (((&raw const (*((Indirection::indirection((& mut mi ).bind_lvalue_const()).as_ptr()  as *const (i32, i32)))).0).bind_lvalue_const()).as_ptr() as *const i32 ) ) ) == ( 4 ) ) ) ));
    let md: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*((PrefixDecrement::prefix_decrement((&mut mi).bind_lvalue())).as_ptr()
            as *mut BidirectionalIterator<(i32, i32)>));
    assert!((( ( ( ( md ) ) == ( ( & mut mi as *mut BidirectionalIterator<(i32, i32)> ) ) ) ) && ( ( ( ( * (((&raw const (*((Indirection::indirection((& mut mi ).bind_lvalue_const()).as_ptr()  as *const (i32, i32)))).0).bind_lvalue_const()).as_ptr() as *const i32 ) ) ) == ( 1 ) ) ) ));
    k = 0;
    let value_0: *const u32 = (((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1)
        .bind_lvalue())
    .as_ptr() as *mut u32);
    assert!(
        (((((((((m).len()).wrapping_add((x1 as usize))).wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((*value_0) as usize)))
            == (21_usize))
    );
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    let mut ptr_counts: Map<*mut i32, (*mut i32, i32)> = Map::new();
    let _dtor_ptr_counts = DestroyGuard::new(&raw mut ptr_counts);
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*(((ptr_counts).subscript(&(ptr_key), || 0_i32)).as_ptr() as *mut i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*(((ptr_counts).subscript(&(ptr_key), || 0_i32)).as_ptr() as *mut i32)) = 2;
    (*(((ptr_counts).subscript(&(ptr_key), || 0_i32)).as_ptr() as *mut i32)) += 3;
    assert!((((ptr_counts).len()) == (2_usize)));
    assert!((((ptr_counts).subscript(&(ptr_key), || 0_i32).read()) == (5)));
    ptr_key = (&mut pk1 as *mut i32);
    assert!((((ptr_counts).subscript(&(ptr_key), || 0_i32).read()) == (1)));
    (*(((ptr_counts).subscript_move((&mut (&mut pk2 as *mut i32)), || 0_i32)).as_ptr()
        as *mut i32)) += 1;
    assert!(
        (((ptr_counts)
            .subscript_move((&mut (&mut pk2 as *mut i32)), || 0_i32)
            .read())
            == (6))
    );
    assert!((((pk1) == (0)) && ((pk2) == (0))));
    {
        let mut t: Map<i64, (i64, i32)> = Map::new();
        let _dtor_t = DestroyGuard::new(&raw mut t);
        (*(((t).subscript_move((&mut (1_i64)), || 0_i32)).as_ptr() as *mut i32)) = 5;
        (*(((t).subscript_move((&mut (2_i64)), || 0_i32)).as_ptr() as *mut i32)) += 3;
        (*(((t).subscript_move((&mut (3_i64)), || 0_i32)).as_ptr() as *mut i32)).postfix_inc();
        let r: *mut i32 =
            &mut (*(((t).subscript_move((&mut (1_i64)), || 0_i32)).as_ptr() as *mut i32));
        (*r) = 6;
        let mut p: *mut i32 = (&mut (*(((t).subscript_move((&mut (2_i64)), || 0_i32)).as_ptr()
            as *mut i32)) as *mut i32);
        (*p) = 4;
        inc_2(LvalueRef::bind(
            &mut (*(((t).subscript_move((&mut (3_i64)), || 0_i32)).as_ptr() as *mut i32)),
        ));
        swap(
            (((t).subscript_move((&mut (1_i64)), || 0_i32)).as_ptr() as *mut i32).bind_lvalue(),
            (((t).subscript_move((&mut (2_i64)), || 0_i32)).as_ptr() as *mut i32).bind_lvalue(),
        );
        let mut x: i32 = (((t).subscript_move((&mut (1_i64)), || 0_i32).read())
            + ((t).subscript_move((&mut (2_i64)), || 0_i32).read()));
        assert!(
            (((((x) == (10)) && (((t).subscript_move((&mut (1_i64)), || 0_i32).read()) == (4)))
                && (((t).subscript_move((&mut (2_i64)), || 0_i32).read()) == (6)))
                && (((t).subscript_move((&mut (3_i64)), || 0_i32).read()) == (2)))
        );
    }
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, i32)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write(((cpp_move!(args_2)), (cpp_move!(args_3))));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, i32)>, (RvalueRef<(i32, i32)>,), OrphanRuleMarker>
    for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (RvalueRef<(i32, i32)>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args = (args.as_ptr() as *mut (i32, i32));
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ((args).bind_rvalue(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Point)>,
        (LvalueRef<i32>, RvalueRef<Point>),
        OrphanRuleMarker,
    > for (i32, Point)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Point)>>,
        p: *mut (i32, Point),
        __args: (LvalueRef<i32>, RvalueRef<Point>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Point)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut Point);
        &({
            let __p: *mut (i32, Point) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
impl Constructor<()> for Point {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
