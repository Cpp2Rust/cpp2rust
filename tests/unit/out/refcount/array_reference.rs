extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn len_0(s: Ptr<i8>) -> i32 {
    let mut n: i32 = 0;
    'loop_: while (((elem!(s, n).read()) as i32) != (('\0' as i8) as i32)) {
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
pub fn sum_2(a: Ptr<i32>) -> i32 {
    return (((elem!(a, 0).read()) + (elem!(a, 1).read())) + (elem!(a, 2).read()));
}
pub fn fill_3(a: Ptr<i32>, mut v: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                elem!(a, i).write(v);
            }
            i.prefix_inc();
        }
    }
}
pub fn sum_twice_4(a: Ptr<i32>) -> i32 {
    return (({ sum_2((a).clone()) }) + ({ sum_2((a).clone()) }));
}
pub fn sum_ptr_5(mut p: Ptr<i32>) -> i32 {
    return (((elem!(p, 0).read()) + (elem!(p, 1).read())) + (elem!(p, 2).read()));
}
pub fn sum_decayed_6(a: Ptr<i32>) -> i32 {
    return ({ sum_ptr_5((a).clone()) });
}
pub fn bump_ptr_7(mut p: Ptr<i32>) {
    {
        elem!(p, 0).with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn bump_decayed_8(a: Ptr<i32>) {
    ({ bump_ptr_7((a).clone()) });
}
pub fn fill_and_sum_9(a: Ptr<i32>, mut v: i32, out: LvalueRef<i32>) {
    let out = out.as_pointer();
    ({ fill_3((a).clone(), v) });
    let __rhs = ({ sum_twice_4((a).clone()) });
    out.write(__rhs);
}
pub fn pick_10(s: Ptr<i8>) -> Ptr<i8> {
    return (s).clone();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn sum_points_11(p: Ptr<Point>) -> i32 {
    return ({
        ({ ({ elem!(p, 0).with(|__s| __s.x) } + { elem!(p, 0).with(|__s| __s.y) }) } + {
            elem!(p, 1).with(|__s| __s.x)
        })
    } + { elem!(p, 1).with(|__s| __s.y) });
}
pub fn shift_points_12(p: Ptr<Point>, mut d: i32) {
    {
        field!(elem!(p, 0), x).with_mut(|__v| *__v = *__v + d)
    };
    {
        field!(elem!(p, 1), y).with_mut(|__v| *__v = *__v + d)
    };
}
pub fn total_len_13(names: Ptr<Ptr<i8>>) -> i32 {
    return (({ len5_1((elem!(names, 0).read())) }) + ({ len5_1((elem!(names, 1).read())) }));
}
thread_local!(
    pub static kTable_14: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(28)]
pub struct Arrays {
    #[offset(0)]
    pub t: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub g: Box<[i32]>,
    #[offset(12)]
    #[byte_size(16)]
    #[array_len(2, 2)]
    pub m: Box<[Box<[i32]>]>,
}
thread_local!(
    pub static global_15: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
);
pub fn get_global_16() -> Ptr<i32> {
    return global_15.with(|v| v.decay());
}
pub fn address_17(r: Ptr<i32>) -> Ptr<Box<[i32]>> {
    return (r.to_array(2));
}
pub fn sum_pointee_18(mut p: Ptr<Box<[i32]>>) -> i32 {
    return ((p.read())[(0) as usize] + (p.read())[(1) as usize]);
}
pub fn test_addresses_19() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    let mut pa: Ptr<Box<[i32]>> = ({ address_17(a.decay()) });
    assert!((({ (pa).clone() } == { (a.as_pointer()) }) && ((pa.read())[(1) as usize] == 2)));
    index!(pa, 0).write(5);
    assert!(
        ({
            ((*a.borrow())[(0) as usize] == 5)
                && (({ sum_pointee_18(({ address_17(a.decay()) })) }) == 7)
        })
    );
    let mut pg: Ptr<Box<[i32]>> = (({ get_global_16() }).to_array(2));
    index!(pg, 1).write(9);
    assert!(
        ((({
            let __idx0 = (1) as usize;
            global_15.with(|rc| rc.borrow()[__idx0])
        }) == 9)
            && ({ (pg).clone() } == { (global_15.with(|v| v.as_pointer())) }))
    );
    let s: Value<Arrays> = Rc::new(RefCell::new(Arrays {
        t: 1,
        g: Box::<[_]>::from([2, 3]),
        m: Box::<[_]>::from([Box::<[_]>::from([4, 5]), Box::<[_]>::from([6, 7])]),
    }));
    let rg: Ptr<i32> = array_field_ptr!(s.as_pointer(), g);
    let mut pf: Ptr<Box<[i32]>> = (rg.to_array(2));
    index!(pf, 1).write(8);
    assert!(
        (((array_elem!(s.as_pointer(), g, 1).read()) == 8)
            && ({ (pf).clone() } == { (field_ptr!(s.as_pointer(), g)) }))
    );
    let row: Ptr<i32> = array_field_ptr!(s.as_pointer(), m).offset(1).decay();
    let mut pr: Ptr<Box<[i32]>> = (row.to_array(2));
    assert!(
        (((pr.read())[(1) as usize] == 7)
            && ({ (pr).clone() } == { (array_field_ptr!(s.as_pointer(), m).offset(1)) }))
    );
    pr.prefix_dec();
    assert!(((pr.read())[(0) as usize] == 4));
    let m: Ptr<Box<[i32]>> = array_field_ptr!(s.as_pointer(), m);
    let mut pm: Ptr<Box<[Box<[i32]>]>> = (m.to_array(2));
    index!(index!(pm, 1), 0).write(66);
    assert!(({ ((*s.borrow()).m[(1) as usize][(0) as usize] == 66) }));
    let mut c: bool = ((*a.borrow())[(0) as usize] == 5);
    let rc: Ptr<i32> = if c { (rg).clone() } else { a.decay() };
    assert!(((elem!(rc, 1).read()) == 8));
    let mut pc: Ptr<Box<[i32]>> = if c {
        (rg.to_array(2))
    } else {
        (a.as_pointer())
    };
    assert!(((pc.read())[(1) as usize] == 8));
    let rp: Ptr<i32> = (rg).clone();
    assert!(((elem!((rp), 1).read()) == 8));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ len_0(Ptr::<i8>::from_string_literal(b"beta"),) }) == 4));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"abcd\0")));
    assert!((({ len_0(buf.decay(),) }) == 4));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    assert!((({ sum_2(arr.decay(),) }) == 6));
    {
        temporary!(__tmp_0: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        assert!(
            (({
                temporary!(__tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))));
                sum_2(__tmp_0.decay())
            }) == 6)
        )
    };
    ({ fill_3(arr.decay(), 7) });
    assert!((({ sum_2(arr.decay(),) }) == 21));
    assert!((({ sum_twice_4(arr.decay(),) }) == 42));
    let out: Value<i32> = Rc::new(RefCell::new(0));
    ({ fill_and_sum_9(arr.decay(), 2, LvalueRef::bind(out.as_pointer())) });
    assert!(({ ((*out.borrow()) == 12) }));
    assert!(({ ((*arr.borrow())[(0) as usize] == 2) }));
    let lit: Ptr<i8> = Ptr::<i8>::from_string_literal(b"beta");
    assert!((({ len_0((lit).clone(),) }) == 4));
    assert!(
        (((elem!(({ pick_10(Ptr::<i8>::from_string_literal(b"beta"),) }), 0).read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!((({ len_0(({ pick_10(buf.decay(),) }),) }) == 4));
    let pts: Value<Box<[Point]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
    ])));
    assert!((({ sum_points_11(pts.decay(),) }) == 10));
    ({ shift_points_12(pts.decay(), 10) });
    assert!(({ (*pts.borrow())[(0) as usize].x } == 11));
    assert!(({ (*pts.borrow())[(1) as usize].y } == 14));
    assert!((({ sum_points_11(pts.decay(),) }) == 30));
    assert!((({ sum_decayed_6(arr.decay(),) }) == ({ sum_2(arr.decay(),) })));
    ({ bump_decayed_8(arr.decay()) });
    assert!(({ ((*arr.borrow())[(0) as usize] == 3) }));
    let names: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"ab"),
        Ptr::<i8>::from_string_literal(b"cde"),
    ])));
    assert!((({ total_len_13(names.decay(),) }) == 5));
    let rows: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut p: Ptr<Box<[i32]>> = rows.decay();
    p.prefix_inc();
    assert!(({ p.decay() } == { (rows.decay().offset(1).decay().offset(0)) }));
    let r: Ptr<i32> = p.decay();
    assert!(((elem!(r, 0).read()) == 4));
    assert!((({ sum_2((r).clone(),) }) == 15));
    assert!((({ sum_2(p.decay(),) }) == 15));
    let mut q: Ptr<Box<[i32]>> = rows.decay();
    assert!((({ sum_2(q.offset((1) as isize).decay(),) }) == 15));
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
        (((key.decay().offset(1)).to_any()).memcmp(
            &((kTable_14.with(|v| v.decay()).offset(1).decay()).to_any()),
            (::std::mem::size_of::<[i32; 3]>())
        ) == 0)
    );
    assert!(
        (((key.decay().offset(1)).to_any()).memcmp(
            &((kTable_14.with(|v| v.decay()).offset(0).decay()).to_any()),
            (::std::mem::size_of::<[i32; 3]>())
        ) != 0)
    );
    assert!(
        ((({
            let __idx0 = (1) as usize;
            let __idx1 = (2) as usize;
            kTable_14.with(|rc| rc.borrow()[__idx0][__idx1])
        }) == 6)
            && (({
                let __idx0 = (0) as usize;
                let __idx1 = (1) as usize;
                kTable_14.with(|rc| rc.borrow()[__idx0][__idx1])
            }) == 2))
    );
    ({ test_addresses_19() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = kTable_14.with(|_| ());
    let _ = global_15.with(|_| ());
}
