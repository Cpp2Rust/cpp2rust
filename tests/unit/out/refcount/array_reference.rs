extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn len_0(s: LvalueRef<Const<Box<[i8]>>>) -> i32 {
    let s = s.as_pointer();
    let mut n: i32 = 0;
    'loop_: while (((elem!(s.decay(), n).read()) as i32) != (('\0' as i8) as i32)) {
        n.prefix_inc();
    }
    return n;
}
pub fn len5_1(mut s: Ptr<i8>) -> i32 {
    let mut n: i32 = 0;
    'loop_: while (((elem!(s, n).read()) as i32) != (('\0' as i8) as i32)) {
        n.prefix_inc();
    }
    return n;
}
pub fn sum_2(a: LvalueRef<Const<Box<[i32]>>>) -> i32 {
    let a = a.as_pointer();
    return (((elem!(a.decay(), 0).read()) + (elem!(a.decay(), 1).read()))
        + (elem!(a.decay(), 2).read()));
}
pub fn fill_3(a: LvalueRef<Box<[i32]>>, mut v: i32) {
    let a = a.as_pointer();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                elem!(a.decay(), i).write(v);
            }
            i.prefix_inc();
        }
    }
}
pub fn sum_twice_4(a: LvalueRef<Const<Box<[i32]>>>) -> i32 {
    let a = a.as_pointer();
    return (({ sum_2(LvalueRef::bind((a).clone())) }) + ({ sum_2(LvalueRef::bind((a).clone())) }));
}
pub fn sum_ptr_5(mut p: Ptr<i32>) -> i32 {
    return (((elem!(p, 0).read()) + (elem!(p, 1).read())) + (elem!(p, 2).read()));
}
pub fn sum_decayed_6(a: LvalueRef<Const<Box<[i32]>>>) -> i32 {
    let a = a.as_pointer();
    return ({ sum_ptr_5(a.decay()) });
}
pub fn bump_ptr_7(mut p: Ptr<i32>) {
    {
        elem!(p, 0).with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn bump_decayed_8(a: LvalueRef<Box<[i32]>>) {
    let a = a.as_pointer();
    ({ bump_ptr_7(a.decay()) });
}
pub fn fill_and_sum_9(a: LvalueRef<Box<[i32]>>, mut v: i32, out: LvalueRef<i32>) {
    let a = a.as_pointer();
    let out = out.as_pointer();
    ({ fill_3(LvalueRef::bind((a).clone()), v) });
    let __rhs = ({ sum_twice_4(LvalueRef::bind((a).clone())) });
    out.write(__rhs);
}
pub fn pick_10(s: LvalueRef<Const<Box<[i8]>>>) -> LvalueRef<Const<Box<[i8]>>> {
    let s = s.as_pointer();
    return LvalueRef::bind((s).clone());
}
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
pub fn sum_points_11(p: LvalueRef<Const<Box<[Point]>>>) -> i32 {
    let p = p.as_pointer();
    return ({
        ({
            ({ elem!(p.decay(), 0).with(|__s| __s.x) } + { elem!(p.decay(), 0).with(|__s| __s.y) })
        } + { elem!(p.decay(), 1).with(|__s| __s.x) })
    } + { elem!(p.decay(), 1).with(|__s| __s.y) });
}
pub fn shift_points_12(p: LvalueRef<Box<[Point]>>, mut d: i32) {
    let p = p.as_pointer();
    {
        field!(elem!(p.decay(), 0), x).with_mut(|__v| *__v = *__v + d)
    };
    {
        field!(elem!(p.decay(), 1), y).with_mut(|__v| *__v = *__v + d)
    };
}
pub fn total_len_13(names: LvalueRef<Box<[Ptr<i8>]>>) -> i32 {
    let names = names.as_pointer();
    return (({ len5_1((elem!(names.decay(), 0).read())) })
        + ({ len5_1((elem!(names.decay(), 1).read())) }));
}
thread_local!(
    pub static kTable_14: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            len_0(LvalueRef::bind(
                Ptr::<i8>::from_string_literal(b"beta").cast_mut(),
            ))
        }) == 4)
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"abcd\0")));
    assert!((({ len_0(LvalueRef::bind(buf.as_pointer()),) }) == 4));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    assert!((({ sum_2(LvalueRef::bind(arr.as_pointer()),) }) == 6));
    {
        temporary!(__tmp_0: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        assert!(
            (({
                temporary!(__tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))));
                sum_2(LvalueRef::bind(__tmp_0.as_pointer()))
            }) == 6)
        )
    };
    ({ fill_3(LvalueRef::bind(arr.as_pointer()), 7) });
    assert!((({ sum_2(LvalueRef::bind(arr.as_pointer()),) }) == 21));
    assert!((({ sum_twice_4(LvalueRef::bind(arr.as_pointer()),) }) == 42));
    let out: Value<i32> = Rc::new(RefCell::new(0));
    ({
        fill_and_sum_9(
            LvalueRef::bind(arr.as_pointer()),
            2,
            LvalueRef::bind(out.as_pointer()),
        )
    });
    assert!(({ ((*out.borrow()) == 12) }));
    assert!(({ ((*arr.borrow())[(0) as usize] == 2) }));
    let lit: Ptr<Box<[i8]>> = Ptr::<i8>::from_string_literal(b"beta").cast_mut();
    assert!((({ len_0(LvalueRef::bind((lit).clone()),) }) == 4));
    assert!(
        (((elem!(
            ({
                pick_10(LvalueRef::bind(
                    Ptr::<i8>::from_string_literal(b"beta").cast_mut(),
                ))
            })
            .as_pointer()
            .decay(),
            0
        )
        .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        (({
            len_0(LvalueRef::bind(
                ({ pick_10(LvalueRef::bind(buf.as_pointer())) }).as_pointer(),
            ))
        }) == 4)
    );
    let pts: Value<Box<[Point]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
    ])));
    assert!((({ sum_points_11(LvalueRef::bind(pts.as_pointer()),) }) == 10));
    ({ shift_points_12(LvalueRef::bind(pts.as_pointer()), 10) });
    assert!(({ (*pts.borrow())[(0) as usize].x } == 11));
    assert!(({ (*pts.borrow())[(1) as usize].y } == 14));
    assert!((({ sum_points_11(LvalueRef::bind(pts.as_pointer()),) }) == 30));
    assert!(
        (({ sum_decayed_6(LvalueRef::bind(arr.as_pointer()),) })
            == ({ sum_2(LvalueRef::bind(arr.as_pointer()),) }))
    );
    ({ bump_decayed_8(LvalueRef::bind(arr.as_pointer())) });
    assert!(({ ((*arr.borrow())[(0) as usize] == 3) }));
    let names: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"ab").cast_mut().decay(),
        Ptr::<i8>::from_string_literal(b"cde").cast_mut().decay(),
    ])));
    assert!((({ total_len_13(LvalueRef::bind(names.as_pointer()),) }) == 5));
    let rows: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut p: Ptr<Box<[i32]>> = rows.decay();
    p.prefix_inc();
    assert!(({ p.decay() } == { (rows.decay().offset(1).decay().offset(0)) }));
    let r: Ptr<Box<[i32]>> = (p).clone();
    assert!(((elem!(r.decay(), 0).read()) == 4));
    assert!((({ sum_2(LvalueRef::bind((r).clone()),) }) == 15));
    assert!((({ sum_2(LvalueRef::bind((p).clone()),) }) == 15));
    let mut q: Ptr<Box<[i32]>> = rows.decay();
    assert!((({ sum_2(LvalueRef::bind(q.offset((1) as isize)),) }) == 15));
    assert!(({ q.offset((1) as isize).decay() } == { (rows.decay().offset(1).decay().offset(0)) }));
    elem!(q.offset((1) as isize).decay(), 2).write(8);
    assert!(
        ({
            ((*rows.borrow())[(1) as usize][(2) as usize] == 8)
                && ((*rows.borrow())[(0) as usize][(2) as usize] == 3)
        })
    );
    (*rows.borrow_mut())[(0) as usize][(1) as usize] =
        { (*rows.borrow())[(0) as usize][(2) as usize] };
    elem!(q.offset((1) as isize).decay(), 0)
        .write((elem!(q.offset((0) as isize).decay(), 1).read()));
    {
        let __rhs = (elem!(q.offset((0) as isize).decay(), 2).read());
        elem!(q.offset((1) as isize).decay(), 1).with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ({
            (((*rows.borrow())[(0) as usize][(1) as usize] == 3)
                && ((*rows.borrow())[(1) as usize][(0) as usize] == 3))
                && ((*rows.borrow())[(1) as usize][(1) as usize] == 8)
        })
    );
    assert!(
        (((rows.decay().offset(1).decay().offset(2)) - (rows.decay().offset(1).decay().offset(0)))
            as i64
            == 2_i64)
    );
    let key: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 4, 5, 6])));
    assert!(
        ((key.decay().offset(1)).to_any().memcmp(
            &(kTable_14.with(|v| v.decay()).offset(1).decay()).to_any(),
            ::std::mem::size_of::<[i32; 3]>()
        ) == 0)
    );
    assert!(
        ((key.decay().offset(1)).to_any().memcmp(
            &(kTable_14.with(|v| v.decay()).offset(0).decay()).to_any(),
            ::std::mem::size_of::<[i32; 3]>()
        ) != 0)
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            let __idx1 = (2) as usize;
            kTable_14.with(|rc| rc.borrow()[__idx0][__idx1])
        }) == 6)
            && (({
                let __idx0 = (0) as usize;
                let __idx1 = (1) as usize;
                kTable_14.with(|rc| rc.borrow()[__idx0][__idx1])
            }) == 2)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = kTable_14.with(|_| ());
}
