extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct TestAllocator_int_ {}
impl TestAllocator_int_ {
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<i32> {
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<i32>, mut _a1: usize) {
        p.delete();
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct TestAllocator_double_ {}
impl TestAllocator_double_ {
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<f64> {
        return Ptr::alloc_array((0..n).map(|_| 0_f64).collect::<Box<[f64]>>());
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<f64>, mut _a1: usize) {
        p.delete();
    }
}
pub fn copy_0(mut copy_vector: Vec<i32>) {}
pub fn fn_1(v: Ptr<Vec<i32>>, v3: Vec<i32>) {
    let v3: Value<Vec<i32>> = Rc::new(RefCell::new(v3));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(20));
        MoveConstructible::push_moved(&v, __tmp_0.as_pointer())
    });
    let mut x: i32 = 0_i32;
    let mut v4: Ptr<Vec<i32>> = (v3.as_pointer());
    let v2: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(0));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_1.as_pointer())
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_2.as_pointer())
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_3.as_pointer())
    });
    x = (index!(v, 2_usize).read());
    (*v2.borrow_mut())[0_usize] = 1;
    elem!(
        (if true { (v3.as_pointer()) } else { (v).clone() }).decay(),
        0_usize
    )
    .write(7);
    index!(v4, 1_usize).write(13);
    assert!((x == 6));
    assert!(((v.decay().read()) == 4));
    assert!(((index!(v, 1_usize).read()) == 5));
    assert!(((index!(v, 2_usize).read()) == 6));
    assert!(
        ({
            (({
                let __n = (*v.upgrade().deref()).len() - 1;
                v.decay().offset((__n) as isize)
            }
            .read())
                == 20)
        })
    );
    assert!(({ (*v3.borrow())[0_usize] } == 7));
    assert!(({ (*v3.borrow())[1_usize] } == 13));
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(20));
        MoveConstructible::push_moved(&v, __tmp_4.as_pointer())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v1: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    assert!(({ ((*v1.borrow()).len() == 0_usize) }));
    assert!(({ (*v1.borrow()).is_empty() }));
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v1.as_pointer(), __tmp_5.as_pointer())
    });
    assert!(({ !((*v1.borrow()).is_empty()) }));
    (*v1.borrow_mut()).pop();
    assert!(({ (*v1.borrow()).is_empty() }));
    let mut s1: usize = (*v1.borrow()).len();
    (*v1.borrow_mut()).resize_with(100_usize, || 0_i32);
    assert!(({ ((*v1.borrow()).len() == 100_usize) }));
    assert!(({ (*v1.borrow())[99_usize] } == 0));
    (*v1.borrow_mut())[0_usize] = 40;
    (*v1.borrow_mut())[99_usize] = 50;
    assert!(({ (*v1.borrow())[0_usize] } == 40));
    assert!(({ (*v1.borrow())[99_usize] } == 50));
    let v2: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    assert!(({ ((*v2.borrow()).len() == 0_usize) }));
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_6.as_pointer())
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(2));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_7.as_pointer())
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(3));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_8.as_pointer())
    });
    assert!(({ ((*v2.borrow()).len() == 3_usize) }));
    {
        let mut __tmp_9 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        v2.as_pointer()
            .with_mut(|__v: &mut Vec<i32>| __v.remove(__tmp_9.index()));
        (__tmp_9).clone()
    };
    assert!(({ ((*v2.borrow()).len() == 2_usize) }));
    assert!(({ (*v2.borrow())[0_usize] } == 2));
    assert!(({ (*v2.borrow())[1_usize] } == 3));
    {
        let mut __tmp_10 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        let __a2 = 100;
        (*v2.borrow_mut()).insert(__tmp_10.index(), __a2);
        (__tmp_10).clone()
    };
    ({ copy_0(copy_constructed(v2.as_pointer())) });
    assert!(({ ((*v2.borrow()).len() == 3_usize) }));
    assert!(({ (*v2.borrow())[0_usize] } == 100));
    assert!(({ (*v2.borrow())[1_usize] } == 2));
    assert!(({ (*v2.borrow())[2_usize] } == 3));
    let mut s2: usize = (*v2.borrow()).len();
    let v3: Value<Vec<i32>> = Rc::new(RefCell::new(
        (0..100_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(1)).as_pointer().clone()))
            .collect(),
    ));
    assert!(({ ((*v3.borrow()).len() == 100_usize) }));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!(({ (*v3.borrow())[(i as usize)] } == 1));
            }
            i.prefix_inc();
        }
    }
    let v6: Value<Vec<f64>> = Rc::new(RefCell::new(
        (0..s2)
            .map(|_| copy_constructed(Rc::new(RefCell::new(2_f64)).as_pointer().clone()))
            .collect(),
    ));
    assert!(({ ((*v6.borrow()).len() == s2) }));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!(({ (*v6.borrow())[(i as usize)] } == 2_f64));
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = v6.decay();
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = v3.decay();
    assert!(((p2.read()) == 1));
    assert!(({ (*v3.borrow())[0_usize] } == 1));
    assert!(({ (*v3.borrow())[1_usize] } == 1));
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!(({ (*v3.borrow())[0_usize] } == 99));
    assert!(({ (*v3.borrow())[1_usize] } == 1));
    p2.prefix_inc();
    p2.write(98);
    assert!(({ (*v3.borrow())[0_usize] } == 99));
    assert!(({ (*v3.borrow())[1_usize] } == 98));
    assert!(({ ((*v3.borrow()).capacity() == 100_usize) }));
    assert!(({ ((*v3.borrow()).len() == 100_usize) }));
    v3.with_mut(|__b0| {
        if 200_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(200_usize - len_0 as usize);
        }
    });
    assert!(({ ((*v3.borrow()).capacity() == 200_usize) }));
    assert!(({ ((*v3.borrow()).len() == 100_usize) }));
    v3.with_mut(|__b0| {
        if 50_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(50_usize - len_0 as usize);
        }
    });
    assert!(({ ((*v3.borrow()).capacity() == 200_usize) }));
    assert!(({ ((*v3.borrow()).len() == 100_usize) }));
    v3.with_mut(|__b0| {
        if 200_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(200_usize - len_0 as usize);
        }
    });
    assert!(({ ((*v3.borrow()).capacity() == 200_usize) }));
    assert!(({ ((*v3.borrow()).len() == 100_usize) }));
    v3.with_mut(|__b0| {
        if 201_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(201_usize - len_0 as usize);
        }
    });
    assert!(({ ((*v3.borrow()).capacity() == 201_usize) }));
    assert!(({ ((*v3.borrow()).len() == 100_usize) }));
    assert!(
        ({
            (({
                let __n = (*v2.borrow()).len() - 1;
                v2.decay().offset((__n) as isize)
            }
            .read())
                == 3)
        })
    );
    assert!(
        ({
            (({
                let __n = (*v3.borrow()).len() - 1;
                v3.decay().offset((__n) as isize)
            }
            .read())
                == 1)
        })
    );
    assert!(
        ({
            (({
                let __n = (*v6.borrow()).len() - 1;
                v6.decay().offset((__n) as isize)
            }
            .read())
                == 2_f64)
        })
    );
    let ref0: Ptr<f64> = {
        let __n = (*v6.borrow()).len() - 1;
        v6.decay().offset((__n) as isize)
    };
    ref0.write(5_f64);
    assert!(
        ({
            (({
                let __n = (*v6.borrow()).len() - 1;
                v6.decay().offset((__n) as isize)
            }
            .read())
                == 5_f64)
        })
    );
    let mut x0: f64 = ({
        let __n = (*v6.borrow()).len() - 1;
        v6.decay().offset((__n) as isize)
    }
    .read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!(
        ({
            (({
                let __n = (*v6.borrow()).len() - 1;
                v6.decay().offset((__n) as isize)
            }
            .read())
                == 5_f64)
        })
    );
    let mut idx: i32 = 0;
    assert!(
        ({
            (({
                let mut __tmp_11 = { (idx as usize) };
                if __tmp_11 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_11) as isize)
            }
            .read())
                == 2_f64)
        })
    );
    assert!(
        ({
            (({
                let mut __tmp_12 = { (s2).wrapping_sub(1_usize) };
                if __tmp_12 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_12) as isize)
            }
            .read())
                == 5_f64)
        })
    );
    let ref1: Ptr<f64> = {
        let mut __tmp_13 = { (s2).wrapping_sub(1_usize) };
        if __tmp_13 >= (*v6.borrow()).len() {
            panic!("out of bounds access")
        }
        v6.decay().offset((__tmp_13) as isize)
    };
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        ({
            (({
                let mut __tmp_14 = { (s2).wrapping_sub(1_usize) };
                if __tmp_14 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_14) as isize)
            }
            .read())
                == 6.5_f64)
        })
    );
    let mut x1: f64 = ({
        let mut __tmp_15 = { (s2).wrapping_sub(1_usize) };
        if __tmp_15 >= (*v6.borrow()).len() {
            panic!("out of bounds access")
        }
        v6.decay().offset((__tmp_15) as isize)
    }
    .read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        ({
            (({
                let mut __tmp_16 = { (s2).wrapping_sub(1_usize) };
                if __tmp_16 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_16) as isize)
            }
            .read())
                == 6.5_f64)
        })
    );
    let v7: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let v8: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_17: Value<i32> = Rc::new(RefCell::new(4));
        MoveConstructible::push_moved(&v7.as_pointer(), __tmp_17.as_pointer())
    });
    ({
        let __tmp_18: Value<i32> = Rc::new(RefCell::new(5));
        MoveConstructible::push_moved(&v7.as_pointer(), __tmp_18.as_pointer())
    });
    ({
        let __tmp_19: Value<i32> = Rc::new(RefCell::new(6));
        MoveConstructible::push_moved(&v7.as_pointer(), __tmp_19.as_pointer())
    });
    ({
        let __tmp_20: Value<i32> = Rc::new(RefCell::new(8));
        MoveConstructible::push_moved(&v8.as_pointer(), __tmp_20.as_pointer())
    });
    ({
        let __tmp_21: Value<i32> = Rc::new(RefCell::new(9));
        MoveConstructible::push_moved(&v8.as_pointer(), __tmp_21.as_pointer())
    });
    ({ fn_1(v7.as_pointer(), copy_constructed(v8.as_pointer())) });
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let mut v9: Vec<u32> = {
        let __v: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<u32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<u32>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<Ptr<u32>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v9.len() == 3_usize));
    assert!(((v9[0_usize] == 1_u32) && (v9[1_usize] == 2_u32)) && (v9[2_usize] == 3_u32));
    let mut v10: Vec<u64> = {
        let __v: Value<Vec<u64>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<u32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<u32>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<Ptr<u32>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v10.len() == 3_usize));
    assert!(((v10[0_usize] == 1_u64) && (v10[1_usize] == 2_u64)) && (v10[2_usize] == 3_u64));
    let mut v11: Vec<i32> = {
        let __v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<u32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<u32>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<Ptr<u32>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v11.len() == 3_usize));
    assert!(((v11[0_usize] == 1) && (v11[1_usize] == 2)) && (v11[2_usize] == 3));
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let mut v12: Vec<u32> = {
        let __v: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src1.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src1.decay().to_end()));
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<u32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<u32>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<Ptr<u32>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v12.len() == 3_usize));
    assert!(((v12[0_usize] == 1_u32) && (v12[1_usize] == 2_u32)) && (v12[2_usize] == 3_u32));
    let buf: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::new([10_u8, 20_u8, 30_u8, 40_u8, 50_u8])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    let mut v13: Vec<u8> = {
        let __v: Value<Vec<u8>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u8>> = Rc::new(RefCell::new((start).clone()));
        let __last: Value<Ptr<u8>> = Rc::new(RefCell::new(start.offset((len) as isize)));
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<u8> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<u8>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<Ptr<u8>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u8>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v13.len() == 5_usize));
    assert!(((v13[0_usize] as i32) == 10) && ((v13[4_usize] as i32) == 50));
    assert!(
        ({
            (((s1).wrapping_add(s2)).wrapping_add(
                (({
                    if 0_usize >= (*v2.borrow()).len() {
                        panic!("out of bounds access")
                    }
                    v2.decay().offset((0_usize) as isize)
                }
                .read()) as usize),
            ) == 103_usize)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
