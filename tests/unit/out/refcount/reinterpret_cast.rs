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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Pair {
    #[offset(0)]
    pub lo: u16,
    #[offset(2)]
    pub hi: u16,
}
impl Pair {
    pub fn sum(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_pointer();
        return (((this.with(|__s| __s.lo) as i32) + (this.with(|__s| __s.hi) as i32)) as u32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct WithArray {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
pub fn as_u32_0(x: LvalueRef<i32>) -> LvalueRef<u32> {
    let x = x.as_pointer();
    return LvalueRef::bind(x.reinterpret_cast::<u32>());
}
pub fn only_read_1() -> u32 {
    let x: Value<i32> = Rc::new(RefCell::new(-1_i32));
    return (x.as_pointer().reinterpret_cast::<u32>().read());
}
pub fn take_arr_ref_2(a: Ptr<u32>) -> u32 {
    return (elem!(a, 0).read()).wrapping_add((elem!(a, 1).read()));
}
pub fn ret_arr_ref_3(a: Ptr<i32>) -> Ptr<u32> {
    return a.reinterpret_cast::<u32>();
}
pub fn subscript_ptr_casts_on_arr_ref_4(a: Ptr<i32>, ca: Ptr<i32>) -> u32 {
    let mut u: u32 = (elem!(a.reinterpret_cast::<u32>(), 1).read());
    let mut s: i32 = (elem!(a.reinterpret_cast::<i32>(), 1).read());
    let mut c: i32 = (elem!(ca, 1).read());
    elem!(a.reinterpret_cast::<u32>(), 0).write(77_u32);
    return ((u).wrapping_add((s as u32))).wrapping_add((c as u32));
}
thread_local!(
    pub static side_count_5: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn counted_ref_6(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = x.as_pointer();
    (*side_count_5.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((x).clone());
}
pub fn counted_arr_7(a: Ptr<i32>) -> Ptr<i32> {
    (*side_count_5.with(Value::clone).borrow_mut()).prefix_inc();
    return (a).clone();
}
pub fn test_reference_casts_8() {
    let x: Value<i32> = Rc::new(RefCell::new(-1_i32));
    let u: Ptr<u32> = x.as_pointer().reinterpret_cast::<u32>();
    assert!(((u.read()) == 4294967295_u32));
    u.write(42_u32);
    assert!(({ ((*x.borrow()) == 42) }));
    x.as_pointer().reinterpret_cast::<u32>().write(7_u32);
    assert!(({ ((*x.borrow()) == 7) && ((u.read()) == 7_u32) }));
    x.as_pointer()
        .reinterpret_cast::<u32>()
        .write({ (x.as_pointer().reinterpret_cast::<u32>().read()).wrapping_add(3_u32) });
    assert!(({ ((*x.borrow()) == 10) }));
    x.as_pointer().reinterpret_cast::<u32>().with_mut(|__v| {
        __v.prefix_inc();
    });
    assert!(({ ((*x.borrow()) == 11) }));
    let mut up: Ptr<u32> = (x.as_pointer().reinterpret_cast::<u32>());
    assert!(((up.read()) == 11_u32));
    assert!((({ only_read_1() }) == 4294967295_u32));
    ({ as_u32_0(LvalueRef::bind(x.as_pointer())) })
        .as_pointer()
        .write(99_u32);
    assert!(({ ((*x.borrow()) == 99) }));
    let cx: Value<i32> = Rc::new(RefCell::new(-3_i32));
    let cu: Ptr<u32> = cx.as_pointer().reinterpret_cast::<u32>();
    assert!(((cu.read()) == 4294967293_u32));
    assert!(((cx.as_pointer().reinterpret_cast::<u32>().read()) == 4294967293_u32));
    let rv: Ptr<u32> = x.as_pointer().reinterpret_cast::<u32>();
    assert!(((rv.read()) == 99_u32));
    rv.write(123_u32);
    assert!(({ ((*x.borrow()) == 123) }));
    let packed: Value<u32> = Rc::new(RefCell::new(305419896_u32));
    let first_byte: Ptr<u8> = packed.as_pointer().reinterpret_cast::<u8>();
    assert!((((first_byte.read()) as i32) == 120));
    first_byte.write(153_u8);
    assert!(({ ((*packed.borrow()) == 305419929_u32) }));
    let pr: Ptr<Pair> = packed.as_pointer().reinterpret_cast::<Pair>();
    assert!(
        (((pr.with(|__s| __s.lo) as i32) == 22169) && ((pr.with(|__s| __s.hi) as i32) == 4660))
    );
    assert!(
        (({ Pair::sum(LvalueRef::bind((pr).clone()),) })
            == (22169_u32 as u32).wrapping_add((4660_u32 as u32)))
    );
    field!(pr, hi).write(171_u16);
    assert!(({ ((*packed.borrow()) == 11228825_u32) }));
    let mut copy: Pair = (*packed
        .as_pointer()
        .reinterpret_cast::<Pair>()
        .upgrade()
        .deref());
    assert!((((copy.lo as i32) == 22169) && ((copy.hi as i32) == 171)));
    assert!(
        ((packed
            .as_pointer()
            .reinterpret_cast::<Pair>()
            .with(|__s| __s.lo) as i32)
            == 22169)
    );
    field!(packed.as_pointer().reinterpret_cast::<Pair>(), lo).write(205_u16);
    assert!(({ ((*packed.borrow()) == 11206861_u32) }));
    let a: Value<i32> = Rc::new(RefCell::new(12));
    let b: Value<i32> = Rc::new(RefCell::new(34));
    let pa: Value<Ptr<i32>> = Rc::new(RefCell::new((a.as_pointer())));
    let vp: Ptr<AnyPtr> = pa.as_pointer().reinterpret_cast::<AnyPtr>();
    assert!((((vp.read()).reinterpret_cast::<i32>().read()) == 12));
    vp.write((b.as_pointer()).to_any());
    assert!(({ (((*pa.borrow()).read()) == 34) }));
    let pa2: Ptr<Ptr<i32>> = vp.reinterpret_cast::<Ptr<i32>>();
    assert!((((pa2.read()).read()) == 34));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20])));
    let uarr: Ptr<u32> = arr.decay().reinterpret_cast::<u32>();
    assert!((((elem!(uarr, 0).read()) == 10_u32) && ((elem!(uarr, 1).read()) == 20_u32)));
    elem!(uarr, 1).write(30_u32);
    assert!(({ ((*arr.borrow())[(1) as usize] == 30) }));
    assert!((({ take_arr_ref_2(arr.decay().reinterpret_cast::<u32>(),) }) == 40_u32));
    elem!(({ ret_arr_ref_3(arr.decay(),) }), 0).write(15_u32);
    assert!(({ ((*arr.borrow())[(0) as usize] == 15) }));
    elem!(arr.decay().reinterpret_cast::<u32>(), 1).write(35_u32);
    assert!(({ ((*arr.borrow())[(1) as usize] == 35) }));
    let mut decayed: Ptr<u32> = arr.decay().reinterpret_cast::<u32>();
    assert!((((elem!(decayed, 0).read()) == 15_u32) && ((elem!(decayed, 1).read()) == 35_u32)));
    assert!(((elem!(arr.decay().reinterpret_cast::<u32>(), 1).read()) == 35_u32));
    assert!(
        ({
            (({ subscript_ptr_casts_on_arr_ref_4(arr.decay(), arr.decay()) }) == 105_u32)
                && ((*arr.borrow())[(0) as usize] == 77)
        })
    );
    let arrp: Value<Ptr<i32>> = Rc::new(RefCell::new(arr.decay()));
    assert!(
        ((elem!((arrp.as_pointer().reinterpret_cast::<Ptr<u32>>().read()), 1).read()) == 35_u32)
    );
    {
        let _ptr = arrp.as_pointer().reinterpret_cast::<Ptr<u32>>();
        _ptr.write(_ptr.read() + 1)
    };
    assert!(({ (((*arrp.borrow()).read()) == 35) }));
    {
        let _ptr = arrp.as_pointer().reinterpret_cast::<Ptr<u32>>();
        _ptr.write(_ptr.read() - 1)
    };
    assert!(({ (((*arrp.borrow()).read()) == 77) }));
    let word: Value<u32> = Rc::new(RefCell::new(67305985_u32));
    let bytes: Ptr<u8> = word.as_pointer().reinterpret_cast::<u8>();
    assert!(
        ((((((elem!(bytes, 0).read()) as i32) == 1) && (((elem!(bytes, 1).read()) as i32) == 2))
            && (((elem!(bytes, 2).read()) as i32) == 3))
            && (((elem!(bytes, 3).read()) as i32) == 4))
    );
    elem!(bytes, 2).write(170_u8);
    assert!(({ ((*word.borrow()) == 78250497_u32) }));
    elem!(word.as_pointer().reinterpret_cast::<u8>(), 1).write(187_u8);
    assert!(({ ((*word.borrow()) == 78297857_u32) }));
    assert!((((elem!(word.as_pointer().reinterpret_cast::<u8>(), 1).read()) as i32) == 187));
    let bs: Ptr<u8> = Ptr::<i8>::from_string_literal(b"abc").reinterpret_cast::<u8>();
    assert!(
        ((((((elem!(bs, 0).read()) as i32) == (('a' as i8) as i32))
            && (((elem!(bs, 1).read()) as i32) == (('b' as i8) as i32)))
            && (((elem!(bs, 2).read()) as i32) == (('c' as i8) as i32)))
            && (((elem!(bs, 3).read()) as i32) == 0))
    );
    let pbs: Ptr<u8> = Ptr::<i8>::from_string_literal(b"abc").reinterpret_cast::<u8>();
    assert!(
        ((((elem!(pbs, 0).read()) as i32) == (('a' as i8) as i32))
            && (((elem!(pbs, 3).read()) as i32) == 0))
    );
    assert!(
        (((elem!(
            Ptr::<i8>::from_string_literal(b"abc").reinterpret_cast::<u8>(),
            1
        )
        .read()) as i32)
            == (('b' as i8) as i32))
    );
    let wbs: Ptr<u8> =
        Ptr::<u16>::from_string_literal(&[97 as u16, 0 as u16]).reinterpret_cast::<u8>();
    assert!(
        ((((((elem!(wbs, 0).read()) as i32) == (('a' as i8) as i32))
            && (((elem!(wbs, 1).read()) as i32) == 0))
            && (((elem!(wbs, 2).read()) as i32) == 0))
            && (((elem!(wbs, 3).read()) as i32) == 0))
    );
    let wa: Value<WithArray> = Rc::new(RefCell::new(WithArray {
        tag: 7,
        arr: Box::<[_]>::from([100, 200]),
    }));
    let wa_arr: Ptr<u32> = array_field_ptr!(wa.as_pointer(), arr).reinterpret_cast::<u32>();
    assert!((((elem!(wa_arr, 0).read()) == 100_u32) && ((elem!(wa_arr, 1).read()) == 200_u32)));
    elem!(wa_arr, 0).write(111_u32);
    assert!(((array_elem!(wa.as_pointer(), arr, 0).read()) == 111));
    let wa0: Ptr<u32> = array_field_ptr!(wa.as_pointer(), arr).reinterpret_cast::<u32>();
    wa0.write(112_u32);
    assert!(((array_elem!(wa.as_pointer(), arr, 0).read()) == 112));
    let cstyle: Ptr<u32> = x.as_pointer().reinterpret_cast::<u32>();
    cstyle.write(200_u32);
    assert!(({ ((*x.borrow()) == 200) }));
    x.as_pointer().reinterpret_cast::<u32>().write(201_u32);
    assert!(({ ((*x.borrow()) == 201) }));
    let mut cp: Ptr<i32> = (x.as_pointer());
    (cp).reinterpret_cast::<u32>().write(205_u32);
    assert!(({ ((*x.borrow()) == 205) }));
    let cptr_ref: Ptr<u32> = (cp).reinterpret_cast::<u32>();
    cptr_ref.write(206_u32);
    assert!(({ ((*x.borrow()) == 206) }));
    let cr: Ptr<i32> = x.as_pointer();
    cr.reinterpret_cast::<u32>().write(207_u32);
    assert!(({ ((*x.borrow()) == 207) }));
    let cref_ref: Ptr<u32> = cr.reinterpret_cast::<u32>();
    cref_ref.write(208_u32);
    assert!(({ ((*x.borrow()) == 208) }));
    let func_cast: Ptr<u32> = x.as_pointer().reinterpret_cast::<u32>();
    func_cast.write(202_u32);
    assert!(({ ((*x.borrow()) == 202) }));
    x.as_pointer().reinterpret_cast::<u32>().write(203_u32);
    assert!(({ ((*x.borrow()) == 203) }));
    let roundtrip: Ptr<i32> = x
        .as_pointer()
        .reinterpret_cast::<u32>()
        .reinterpret_cast::<i32>();
    roundtrip.write(204);
    assert!(({ ((*x.borrow()) == 204) }));
    side_count_5.with(|rc| *rc.borrow_mut() = 0);
    {
        match ({ 1_u32 }, {
            ({ counted_ref_6(LvalueRef::bind(a.as_pointer())) })
                .as_pointer()
                .reinterpret_cast::<u32>()
        }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }),
        }
    };
    assert!(({ (side_count_5.with(|rc| *rc.borrow()) == 1) && ((*a.borrow()) == 13) }));
    ({ counted_ref_6(LvalueRef::bind(a.as_pointer())) })
        .as_pointer()
        .reinterpret_cast::<u32>()
        .with_mut(|__v| {
            __v.prefix_inc();
        });
    assert!(({ (side_count_5.with(|rc| *rc.borrow()) == 2) && ((*a.borrow()) == 14) }));
    &(elem!(
        ({ counted_arr_7(arr.decay(),) }).reinterpret_cast::<u32>(),
        1
    )
    .read());
    assert!((side_count_5.with(|rc| *rc.borrow()) == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct WithMatrix {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2, 2)]
    pub m: Box<[Box<[i32]>]>,
}
thread_local!(
    pub static matrix_9: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2]),
        Box::<[_]>::from([3, 4]),
    ])));
);
pub fn sum_matrix_10(m: Ptr<Box<[u32]>>) -> u32 {
    return (((elem!(m.offset((0) as isize).decay(), 0).read())
        .wrapping_add((elem!(m.offset((0) as isize).decay(), 1).read())))
    .wrapping_add((elem!(m.offset((1) as isize).decay(), 0).read())))
    .wrapping_add((elem!(m.offset((1) as isize).decay(), 1).read()));
}
pub fn matrix_at_11(m: Ptr<Box<[i32]>>, mut i: i32, mut j: i32) -> u32 {
    return (elem!(
        m.reinterpret_cast::<u32>()
            .to_array(2)
            .offset((i) as isize)
            .decay(),
        j
    )
    .read());
}
pub fn test_arrays_of_arrays_12() {
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2]),
        Box::<[_]>::from([3, 4]),
    ])));
    let u: Ptr<Box<[u32]>> = m.decay().reinterpret_cast::<u32>().to_array(2);
    elem!(u.offset((1) as isize).decay(), 0).write(9_u32);
    elem!(u.offset((0) as isize).decay(), 1)
        .write({ (elem!(u.offset((0) as isize).decay(), 1).read()).wrapping_add(5_u32) });
    elem!(u.offset((1) as isize).decay(), 1).with_mut(|__v| {
        __v.prefix_inc();
    });
    assert!(
        ({
            (((*m.borrow())[(1) as usize][(0) as usize] == 9)
                && ((*m.borrow())[(0) as usize][(1) as usize] == 7))
                && ((*m.borrow())[(1) as usize][(1) as usize] == 5)
        })
    );
    assert!(
        ((({ sum_matrix_10((u).clone(),) }) == 22_u32)
            && (({ sum_matrix_10(m.decay().reinterpret_cast::<u32>().to_array(2),) }) == 22_u32))
    );
    assert!((({ matrix_at_11(m.decay(), 1, 1,) }) == 5_u32));
    {
        let __begin1: Value<Ptr<Box<[u32]>>> = Rc::new(RefCell::new((u).clone()));
        let __end1: Value<Ptr<Box<[u32]>>> = Rc::new(RefCell::new(u.offset((2_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let row: Ptr<u32> = (*__begin1.borrow()).decay();
            {
                let __begin2: Value<Ptr<u32>> = Rc::new(RefCell::new((row).clone()));
                let __end2: Value<Ptr<u32>> = Rc::new(RefCell::new(row.offset((2_i64) as isize)));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e: Ptr<u32> = (*__begin2.borrow()).clone();
                    e.write((e.read()).wrapping_add(1_u32));
                }
            }
        }
    }
    assert!(
        ({
            ((*m.borrow())[(0) as usize][(0) as usize] == 2)
                && ((*m.borrow())[(1) as usize][(1) as usize] == 6)
        })
    );
    let mut flat: Ptr<u32> = m.decay().offset(1).decay().reinterpret_cast::<u32>();
    assert!(((elem!(flat, 0).read()) == 10_u32));
    let s: Value<WithMatrix> = Rc::new(RefCell::new(WithMatrix {
        m: Box::<[_]>::from([Box::<[_]>::from([1, 2]), Box::<[_]>::from([3, 4])]),
    }));
    elem!(
        array_field_ptr!(s.as_pointer(), m)
            .reinterpret_cast::<u32>()
            .to_array(2)
            .offset((1) as isize)
            .decay(),
        0
    )
    .write(7_u32);
    assert!(({ ((*s.borrow()).m[(1) as usize][(0) as usize] == 7) }));
    assert!(
        ((elem!(
            array_field_ptr!(s.as_pointer(), m).reinterpret_cast::<u32>(),
            2
        )
        .read())
            == 7_u32)
    );
    assert!(
        ((array_field_ptr!(s.as_pointer(), m)
            .offset(1)
            .decay()
            .reinterpret_cast::<u32>()
            .read())
            == 7_u32)
    );
    elem!(
        matrix_9
            .with(|v| v.decay())
            .reinterpret_cast::<u32>()
            .to_array(2)
            .offset((1) as isize)
            .decay(),
        1
    )
    .write(8_u32);
    assert!(
        (({
            let __idx0 = (1) as usize;
            let __idx1 = (1) as usize;
            matrix_9.with(|rc| rc.borrow()[__idx0][__idx1])
        }) == 8)
    );
    let line: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    let w: Ptr<Box<[u16]>> = line.decay().reinterpret_cast::<u16>().to_array(2);
    assert!(
        ((((elem!(w.offset((2) as isize).decay(), 0).read()) as i32) == 3)
            && (((elem!(w.offset((2) as isize).decay(), 1).read()) as i32) == 0))
    );
    elem!(w.offset((2) as isize).decay(), 1).write(1_u16);
    assert!(({ ((*line.borrow())[(2) as usize] == 65539) }));
    let same: Ptr<Box<[i32]>> = line.decay().reinterpret_cast::<i32>().to_array(2);
    elem!(same.offset((1) as isize).decay(), 1).write(40);
    assert!(({ ((*line.borrow())[(3) as usize] == 40) }));
    assert!(((m.decay().reinterpret_cast::<u32>().read()) == 2_u32));
    m.decay().reinterpret_cast::<u32>().write(3_u32);
    assert!(({ ((*m.borrow())[(0) as usize][(0) as usize] == 3) }));
}
pub fn add_one_13(mut x: i32) -> i32 {
    return (x + 1);
}
pub fn test_function_references_14() {
    let g: FnPtr<fn()> = FnPtr::<fn(i32) -> i32>::new(add_one_13).cast::<fn()>();
    let h: FnPtr<fn(i32) -> i32> = g.cast::<fn(i32) -> i32>();
    assert!((({ h.call(1,) }) == 2));
    assert!((({ g.cast::<fn(i32) -> i32>().call(2,) }) == 3));
    let mut p: FnPtr<fn()> = FnPtr::<fn(i32) -> i32>::new(add_one_13).cast::<fn()>();
    assert!((({ p.cast::<fn(i32) -> i32>().call(3,) }) == 4));
    let mut q: FnPtr<fn(i32) -> i32> = (g.cast::<fn(i32) -> i32>());
    assert!(
        ((({ q.call(4,) }) == 5)
            && ({ (q).clone() } == { FnPtr::<fn(i32) -> i32>::new(add_one_13) }))
    );
}
pub fn test_parentheses_and_pointers_15() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    let r: Ptr<u32> = ((a.decay()).reinterpret_cast::<u32>());
    assert!(((elem!((r), 1).read()) == 2_u32));
    assert!(((elem!((a.decay().reinterpret_cast::<u32>()), 1).read()) == 2_u32));
    assert!(((elem!((a.decay().reinterpret_cast::<u32>()), 1).read()) == 2_u32));
    let mut whole: Ptr<Box<[u32]>> = (a.decay().reinterpret_cast::<u32>().to_array(2));
    index!(whole, 1).write(12_u32);
    assert!(({ ((*a.borrow())[(1) as usize] == 12) }));
    assert!((((elem!(lit_16.with(Ptr::clone), 2).read()) as i32) == (('c' as i8) as i32)));
}
thread_local!(
    static lit_16: Ptr<u8> = Ptr::<i8>::from_string_literal(b"abc").reinterpret_cast::<u8>();
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let value: Value<u32> = Rc::new(RefCell::new(67305985_u32));
    let mut bytes: Ptr<u8> = (value.as_pointer()).reinterpret_cast::<u8>();
    assert!((((elem!(bytes, 0).read()) as i32) == 1));
    assert!((((elem!(bytes, 1).read()) as i32) == 2));
    assert!((((elem!(bytes, 2).read()) as i32) == 3));
    assert!((((elem!(bytes, 3).read()) as i32) == 4));
    let arr: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8, 4_u8])));
    let mut arr16: Ptr<u16> = arr.decay().reinterpret_cast::<u16>();
    assert!((((elem!(arr16, 0).read()) as i32) == 513));
    assert!((((elem!(arr16, 1).read()) as i32) == 1027));
    ({ test_reference_casts_8() });
    ({ test_arrays_of_arrays_12() });
    ({ test_function_references_14() });
    ({ test_parentheses_and_pointers_15() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = side_count_5.with(|_| ());
    let _ = matrix_9.with(|_| ());
}
