extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn my_foo_0(mut p: AnyPtr) -> i32 {
    return (p.reinterpret_cast::<i32>().read());
}
pub fn foo_1(mut fn_: FnPtr<fn(AnyPtr) -> i32>, mut pi: Ptr<i32>) -> i32 {
    return ({ fn_.call((pi).to_any()) });
}
pub fn twice_2(mut x: u64) -> u64 {
    return (x).wrapping_mul(2_u64);
}
pub fn twice_in_place_3(x: Ptr<u64>) -> u64 {
    x.write({ (x.read()).wrapping_mul(2_u64) });
    return (x.read());
}
pub fn ret_size_4(mut v: i32) -> usize {
    return ((v + 1) as usize);
}
pub fn call_fn_5(mut f: FnPtr<fn(i32) -> usize>, mut v: i32) -> usize {
    return ({ f.call(v) }).wrapping_mul(2_usize);
}
pub fn identity_hash_6(mut v: bool) -> usize {
    return (v as usize);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable)]
#[byte_size(8)]
pub struct HashHolder_unsigned_long__ptr__bool__ {
    #[offset(0)]
    #[byte_size(8)]
    pub h: FnPtr<fn(bool) -> u64>,
}
impl HashHolder_unsigned_long__ptr__bool__ {
    pub fn constructor_1(this: Ptr<Self>, h: LvalueRef<Const<FnPtr<fn(bool) -> u64>>>) {
        let h = h.as_pointer();
        field!(this, h).write((h.read()));
    }
}
thread_local!(
    pub static total_7: Value<i32> = {
        let __static = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(total_7.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn add_to_total_8(mut x: i32) {
    total_7.with(|rc| *rc.borrow_mut() += x);
}
pub fn pair_sum_9(p: ParameterObject<(Value<i32>, Value<i32>)>) -> i32 {
    let p = p.as_pointer();
    return ((*(*p.upgrade().deref()).0.borrow()) + (*(*p.upgrade().deref()).1.borrow()));
}
pub fn string_size_10(s: ParameterObject<Vec<i8>>) -> usize {
    let s = s.as_pointer();
    return ((*s.upgrade().deref()).len() - 1);
}
pub fn vector_sum_11(v: ParameterObject<CxxVector<i32>>) -> i32 {
    let v = v.as_pointer();
    return ((CxxVector::element(((v).clone()).bind_lvalue(), 0_usize).read())
        + (CxxVector::element(((v).clone()).bind_lvalue(), 1_usize).read()));
}
pub fn is_less_12(o: libcc2rs::StrongOrdering) -> bool {
    let o: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(o));
    return libcc2rs::is_lt(({ (*o.borrow()) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut fn_: FnPtr<fn(AnyPtr) -> i32> = FnPtr::<fn(AnyPtr) -> i32>::null();
    assert!((fn_).is_null());
    assert!(({ (fn_).clone() } != { FnPtr::<fn(AnyPtr) -> i32>::new(my_foo_0) }));
    fn_ = FnPtr::<fn(AnyPtr) -> i32>::new(my_foo_0);
    assert!(!((fn_).is_null()));
    assert!(({ (fn_).clone() } == { FnPtr::<fn(AnyPtr) -> i32>::new(my_foo_0) }));
    let a: Value<i32> = Rc::new(RefCell::new(10));
    assert!(({ ({ ({ foo_1((fn_).clone(), (a.as_pointer()),) }) } == { (*a.borrow()) }) }));
    let mut ul_fn: FnPtr<fn(u64) -> u64> = (FnPtr::<fn(u64) -> u64>::new(twice_2));
    let mut n: usize = 21_usize;
    let mut r: usize = (({ ul_fn.call((n as u64)) }) as usize);
    assert!((r == 42_usize));
    let mut ul_ref_fn: FnPtr<fn(Ptr<u64>) -> u64> =
        (FnPtr::<fn(Ptr<u64>) -> u64>::new(twice_in_place_3));
    let m: Value<usize> = Rc::new(RefCell::new(21_usize));
    let mut q: usize = (({ ul_ref_fn.call((m.as_pointer()).reinterpret_cast::<u64>()) }) as usize);
    assert!((q == 42_usize));
    assert!(({ ((*m.borrow()) == 42_usize) }));
    assert!((({ call_fn_5(FnPtr::<fn(i32) -> usize>::new(ret_size_4), 3,) }) == 8_usize));
    object!(hh, HashHolder_unsigned_long__ptr__bool__, |hh| {
        temporary!(__tmp_0: Value<FnPtr<fn(bool ,) -> u64 > >);
        HashHolder_unsigned_long__ptr__bool__::constructor_1(
            hh.clone(),
            LvalueRef::bind({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        (FnPtr::<fn(bool) -> usize>::new(identity_hash_6))
                            .cast::<fn(bool) -> u64>()
                    ))
                );
                __tmp_0.as_pointer()
            }),
        )
    });
    assert!((({ { (*hh.borrow()).h.clone() }.call(true,) }) == 1_u64));
    let mut handler: FnPtr<fn(i32)> = FnPtr::<fn(i32)>::new(add_to_total_8);
    ({ handler.call(2) });
    ({ handler.call(3) });
    assert!((total_7.with(|rc| *rc.borrow()) == 5));
    let mut pf: FnPtr<fn(ParameterObject<(Value<i32>, Value<i32>)>) -> i32> =
        FnPtr::<fn(ParameterObject<(Value<i32>, Value<i32>)>) -> i32>::new(pair_sum_9);
    {
        temporary!(__tmp_1: Value<(Value<i32>, Value<i32>) >);
        assert!(
            (({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(2))
                    )))
                );
                pf.call(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 3)
        )
    };
    let mut sf: FnPtr<fn(ParameterObject<Vec<i8>>) -> usize> =
        FnPtr::<fn(ParameterObject<Vec<i8>>) -> usize>::new(string_size_10);
    {
        temporary!(__tmp_2: Value<Vec<i8> >);
        assert!(
            (({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __bytes = Ptr::<i8>::from_string_literal(b"abc").to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                sf.call(ParameterObject::bind(__tmp_2.as_pointer()))
            }) == 3_usize)
        )
    };
    let mut vf: FnPtr<fn(ParameterObject<CxxVector<i32>>) -> i32> =
        FnPtr::<fn(ParameterObject<CxxVector<i32>>) -> i32>::new(vector_sum_11);
    {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > );
        temporary!(__tmp_4: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_3: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_3,
                    Constructor::constructor(
                        (__tmp_3.as_pointer()),
                        (({
                            temporary!(
                                __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                                    {
                                        temporary!(
                                            __tmp_5 = Rc::new(RefCell::new(Box::new([1, 2,])))
                                        );
                                        __tmp_5.decay()
                                    },
                                    2
                                )))
                            );
                            __tmp_4.as_pointer()
                        })
                        .bind_parameter_object(),)
                    )
                );
                vf.call(ParameterObject::bind(__tmp_3.as_pointer()))
            }) == 3)
        )
    };
    let mut of: FnPtr<fn(libcc2rs::StrongOrdering) -> bool> =
        FnPtr::<fn(libcc2rs::StrongOrdering) -> bool>::new(is_less_12);
    assert!(
        ({
            of.call(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(1),
                &(2),
            )))
        })
    );
    assert!(
        !({
            of.call(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(2),
                &(1),
            )))
        })
    );
    let o: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
        std::cmp::Ord::cmp(&(1), &(2)),
    )));
    let mut op: Ptr<libcc2rs::StrongOrdering> = (o.as_pointer());
    assert!({
        let __a = libcc2rs::PartialOrdering::from(({ (*op.upgrade().deref()) }));
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = total_7.with(|_| ());
}
