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
pub fn add1_0(mut x: i32) -> i32 {
    return (x + 1);
}
pub fn as_u32_1(x: LvalueRef<i32>) -> LvalueRef<u32> {
    let x = x.as_pointer();
    return LvalueRef::bind(x.reinterpret_cast::<u32>());
}
pub fn only_read_2() -> u32 {
    let x: Value<i32> = Rc::new(RefCell::new(-1_i32));
    return (x.as_pointer().reinterpret_cast::<u32>().read());
}
pub fn take_arr_ref_3(a: Ptr<u32>) -> u32 {
    return (elem!(a, 0).read()).wrapping_add((elem!(a, 1).read()));
}
pub fn ret_arr_ref_4(a: Ptr<i32>) -> Ptr<u32> {
    return a.reinterpret_cast::<u32>();
}
pub fn subscript_ptr_casts_on_arr_ref_5(a: Ptr<i32>, ca: Ptr<i32>) -> u32 {
    let mut u: u32 = (elem!(a.reinterpret_cast::<u32>(), 1).read());
    let mut s: i32 = (elem!(a.reinterpret_cast::<i32>(), 1).read());
    let mut c: i32 = (elem!(ca, 1).read());
    elem!(a.reinterpret_cast::<u32>(), 0).write(77_u32);
    return ((u).wrapping_add((s as u32))).wrapping_add((c as u32));
}
thread_local!(
    pub static side_count_6: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn counted_ref_7(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = x.as_pointer();
    (*side_count_6.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((x).clone());
}
pub fn counted_arr_8(a: Ptr<i32>) -> Ptr<i32> {
    (*side_count_6.with(Value::clone).borrow_mut()).prefix_inc();
    return (a).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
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
    assert!((({ only_read_2() }) == 4294967295_u32));
    ({ as_u32_1(LvalueRef::bind(x.as_pointer())) })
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
    assert!((({ take_arr_ref_3(arr.decay().reinterpret_cast::<u32>(),) }) == 40_u32));
    elem!(({ ret_arr_ref_4(arr.decay(),) }), 0).write(15_u32);
    assert!(({ ((*arr.borrow())[(0) as usize] == 15) }));
    elem!(arr.decay().reinterpret_cast::<u32>(), 1).write(35_u32);
    assert!(({ ((*arr.borrow())[(1) as usize] == 35) }));
    let mut decayed: Ptr<u32> = arr.decay().reinterpret_cast::<u32>();
    assert!((((elem!(decayed, 0).read()) == 15_u32) && ((elem!(decayed, 1).read()) == 35_u32)));
    assert!(((elem!(arr.decay().reinterpret_cast::<u32>(), 1).read()) == 35_u32));
    assert!(
        ({
            (({ subscript_ptr_casts_on_arr_ref_5(arr.decay(), arr.decay()) }) == 105_u32)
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
    let fvoid: FnPtr<fn()> = FnPtr::<fn(i32) -> i32>::new(add1_0).cast::<fn()>();
    let fback: FnPtr<fn(i32) -> i32> = fvoid.cast::<fn(i32) -> i32>();
    assert!((({ fback.call(41,) }) == 42));
    assert!((({ fvoid.cast::<fn(i32) -> i32>().call(99,) }) == 100));
    side_count_6.with(|rc| *rc.borrow_mut() = 0);
    {
        match ({ 1_u32 }, {
            ({ counted_ref_7(LvalueRef::bind(a.as_pointer())) })
                .as_pointer()
                .reinterpret_cast::<u32>()
        }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }),
        }
    };
    assert!(({ (side_count_6.with(|rc| *rc.borrow()) == 1) && ((*a.borrow()) == 13) }));
    ({ counted_ref_7(LvalueRef::bind(a.as_pointer())) })
        .as_pointer()
        .reinterpret_cast::<u32>()
        .with_mut(|__v| {
            __v.prefix_inc();
        });
    assert!(({ (side_count_6.with(|rc| *rc.borrow()) == 2) && ((*a.borrow()) == 14) }));
    &(elem!(
        ({ counted_arr_8(arr.decay(),) }).reinterpret_cast::<u32>(),
        1
    )
    .read());
    assert!((side_count_6.with(|rc| *rc.borrow()) == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = side_count_6.with(|_| ());
}
