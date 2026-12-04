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
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub x: i32,
}
pub fn copy_0(mut copy_vector: Vec<i32>) {}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Foo {
    #[offset(0)]
    #[byte_size(24)]
    pub a: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub b: Vec<i32>,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(Vec::new());
        field!(this, b).write(Vec::new());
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Wrapped {
    #[offset(0)]
    pub v: i32,
}
impl Wrapped {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
pub fn exchange_1(x: Ptr<Vec<i32>>, y: Ptr<Vec<i32>>) {
    x.swap_with(&(y).clone(), |__v| __v.with_mut(std::mem::take));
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
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v1.as_pointer(), __tmp_0.as_pointer())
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
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_1.as_pointer())
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(2));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_2.as_pointer())
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_3.as_pointer())
    });
    assert!(({ ((*v2.borrow()).len() == 3_usize) }));
    {
        let mut __tmp_4 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        v2.as_pointer()
            .with_mut(|__v: &mut Vec<i32>| __v.remove(__tmp_4.index()));
        (__tmp_4).clone()
    };
    assert!(({ ((*v2.borrow()).len() == 2_usize) }));
    assert!(({ (*v2.borrow())[0_usize] } == 2));
    assert!(({ (*v2.borrow())[1_usize] } == 3));
    {
        let mut __tmp_5 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        let __a2 = 100;
        (*v2.borrow_mut()).insert(__tmp_5.index(), __a2);
        (__tmp_5).clone()
    };
    ({ copy_0(copy_constructed(v2.as_pointer())) });
    assert!(({ ((*v2.borrow()).len() == 3_usize) }));
    assert!(({ (*v2.borrow())[0_usize] } == 100));
    assert!(({ (*v2.borrow())[1_usize] } == 2));
    assert!(({ (*v2.borrow())[2_usize] } == 3));
    let x: Value<i32> = Rc::new(RefCell::new(7));
    {
        let mut __tmp_6 =
            { <RandomAccessIterator<i32>>::from(v2.decay().begin().iter_add(1_isize)) };
        let __a2 = copy_constructed(x.as_pointer());
        (*v2.borrow_mut()).insert(__tmp_6.index(), __a2);
        (__tmp_6).clone()
    };
    assert!(({ ((*v2.borrow()).len() == 4_usize) }));
    assert!(({ (*v2.borrow())[0_usize] } == 100));
    assert!(({ (*v2.borrow())[1_usize] } == 7));
    assert!(({ (*v2.borrow())[2_usize] } == 2));
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(9));
        {
            let mut __tmp_7 = { <RandomAccessIterator<i32>>::from(v2.decay().end()) };
            let __off = __tmp_7.index();
            let __copies: Vec<i32> = (0..2_usize)
                .map(|_| copy_constructed(__tmp_8.as_pointer().clone()))
                .collect();
            (*v2.borrow_mut()).splice(__off..__off, __copies);
            (__tmp_7).clone()
        }
    });
    assert!(({ ((*v2.borrow()).len() == 6_usize) }));
    assert!(({ (*v2.borrow())[4_usize] } == 9));
    assert!(({ (*v2.borrow())[5_usize] } == 9));
    {
        let mut __tmp_9 =
            { <RandomAccessIterator<i32>>::from(v2.decay().begin().iter_add(2_isize)) };
        let __off = __tmp_9.index();
        (*v2.borrow_mut()).splice(__off..__off, Vec::from([11, 12, 13]));
        (__tmp_9).clone()
    };
    assert!(({ ((*v2.borrow()).len() == 9_usize) }));
    assert!(({ (*v2.borrow())[1_usize] } == 7));
    assert!(({ (*v2.borrow())[2_usize] } == 11));
    assert!(({ (*v2.borrow())[3_usize] } == 12));
    assert!(({ (*v2.borrow())[4_usize] } == 13));
    assert!(({ (*v2.borrow())[5_usize] } == 2));
    assert!(({ (*v2.borrow())[8_usize] } == 9));
    let src: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([21, 22])));
    {
        let mut __tmp_10 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        let start_idx = __tmp_10.index();
        let temp_vec: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(src.decay().begin()));
        let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(src.decay().end()));
        while ConvertibleTo::<bool>::convert_value(
            <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = temp_vec.borrow().len();
            temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                temp_vec.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        v2.as_pointer().with_mut(|v: &mut Vec<i32>| {
            v.splice(
                start_idx..start_idx,
                Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
            );
        });
        (__tmp_10).clone()
    };
    assert!(({ ((*v2.borrow()).len() == 11_usize) }));
    assert!(({ (*v2.borrow())[0_usize] } == 21));
    assert!(({ (*v2.borrow())[1_usize] } == 22));
    assert!(({ (*v2.borrow())[2_usize] } == 100));
    {
        let mut __tmp_11 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        v2.as_pointer()
            .with_mut(|__v: &mut Vec<i32>| __v.remove(__tmp_11.index()));
        (__tmp_11).clone()
    };
    {
        let mut __tmp_12 = { <RandomAccessIterator<i32>>::from(v2.decay().begin()) };
        v2.as_pointer()
            .with_mut(|__v: &mut Vec<i32>| __v.remove(__tmp_12.index()));
        (__tmp_12).clone()
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    let mut __tmp_13 =
                        { <RandomAccessIterator<i32>>::from(v2.decay().begin().iter_add(1_isize)) };
                    v2.as_pointer()
                        .with_mut(|__v: &mut Vec<i32>| __v.remove(__tmp_13.index()));
                    (__tmp_13).clone()
                };
            }
            i.prefix_inc();
        }
    }
    (*v2.borrow_mut()).pop();
    (*v2.borrow_mut()).pop();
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
    let mut v4: Vec<Ptr<i32>> = Vec::from_fn(100_usize, |_| Ptr::<i32>::null());
    assert!((v4.len() == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < v4.len()) {
            'for_body: {
                assert!((v4[(i as usize)]).is_null());
            }
            i.prefix_inc();
        }
    }
    let mut v5: Vec<Ptr<i32>> = Vec::from_fn(100_usize, |_| Ptr::<i32>::null());
    assert!((v5.len() == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < v5.len()) {
            'for_body: {
                assert!((v5[(i as usize)]).is_null());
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
    let v7: Value<Vec<(Value<Ptr<i32>>, Value<i32>)>> =
        Rc::new(RefCell::new(Vec::from_fn(200_usize, |_| {
            (
                Rc::new(RefCell::new(Ptr::<i32>::null())),
                Rc::new(RefCell::new(0_i32)),
            )
        })));
    assert!(({ ((*v7.borrow()).len() == 200_usize) }));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < 200_u32) {
            'for_body: {
                assert!(
                    ({
                        ((*(*v7.borrow())[(i as usize)].0.borrow()).is_null())
                            && ((*(*v7.borrow())[(i as usize)].1.borrow()) == 0)
                    })
                );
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
        (*{
            let __n = v4.len() - 1;
            &mut v4[__n]
        })
        .is_null()
    );
    assert!(
        (*{
            let __n = v5.len() - 1;
            &mut v5[__n]
        })
        .is_null()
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
                let mut __tmp_14 = { (idx as usize) };
                if __tmp_14 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_14) as isize)
            }
            .read())
                == 2_f64)
        })
    );
    assert!(
        ({
            (({
                let mut __tmp_15 = { (s2).wrapping_sub(1_usize) };
                if __tmp_15 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_15) as isize)
            }
            .read())
                == 5_f64)
        })
    );
    let ref1: Ptr<f64> = {
        let mut __tmp_16 = { (s2).wrapping_sub(1_usize) };
        if __tmp_16 >= (*v6.borrow()).len() {
            panic!("out of bounds access")
        }
        v6.decay().offset((__tmp_16) as isize)
    };
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        ({
            (({
                let mut __tmp_17 = { (s2).wrapping_sub(1_usize) };
                if __tmp_17 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_17) as isize)
            }
            .read())
                == 6.5_f64)
        })
    );
    let mut x1: f64 = ({
        let mut __tmp_18 = { (s2).wrapping_sub(1_usize) };
        if __tmp_18 >= (*v6.borrow()).len() {
            panic!("out of bounds access")
        }
        v6.decay().offset((__tmp_18) as isize)
    }
    .read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        ({
            (({
                let mut __tmp_19 = { (s2).wrapping_sub(1_usize) };
                if __tmp_19 >= (*v6.borrow()).len() {
                    panic!("out of bounds access")
                }
                v6.decay().offset((__tmp_19) as isize)
            }
            .read())
                == 6.5_f64)
        })
    );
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
    let a: Value<S> = Rc::new(RefCell::new(S { x: 1 }));
    let pa: Value<Ptr<S>> = Rc::new(RefCell::new((a.as_pointer())));
    let v8: Value<Vec<Ptr<Ptr<S>>>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_20: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
        MoveConstructible::push_moved(&v8.as_pointer(), __tmp_20.as_pointer())
    });
    assert!(({ (((*v8.borrow())[0_usize].read()).with(|__s| __s.x) == 1) }));
    let ppa: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
    let v9: Value<Vec<Ptr<Ptr<Ptr<S>>>>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_21: Value<Ptr<Ptr<Ptr<S>>>> = Rc::new(RefCell::new((ppa.as_pointer())));
        MoveConstructible::push_moved(&v9.as_pointer(), __tmp_21.as_pointer())
    });
    field!((((*v9.borrow())[0_usize].read()).read()), x).write(2);
    assert!(({ (*a.borrow()).x } == 2));
    let v10: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3])));
    let v11: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([4])));
    v10.as_pointer()
        .swap_with(&v11.as_pointer(), |__v| __v.with_mut(std::mem::take));
    assert!(
        ({
            ((((*v10.borrow()).len() == 1_usize) && ({ (*v10.borrow())[0_usize] } == 4))
                && ((*v11.borrow()).len() == 3_usize))
                && ({ (*v11.borrow())[2_usize] } == 3)
        })
    );
    object!(foo, Foo::constructor_1());
    ({
        let __tmp_22: Value<i32> = Rc::new(RefCell::new(5));
        MoveConstructible::push_moved(
            &field_ref!(foo.as_pointer(), a).as_pointer(),
            __tmp_22.as_pointer(),
        )
    });
    ({
        let __tmp_23: Value<i32> = Rc::new(RefCell::new(6));
        MoveConstructible::push_moved(
            &field_ref!(foo.as_pointer(), b).as_pointer(),
            __tmp_23.as_pointer(),
        )
    });
    ({
        let __tmp_24: Value<i32> = Rc::new(RefCell::new(7));
        MoveConstructible::push_moved(
            &field_ref!(foo.as_pointer(), b).as_pointer(),
            __tmp_24.as_pointer(),
        )
    });
    field_ref!(foo.as_pointer(), a)
        .as_pointer()
        .swap_with(&field_ref!(foo.as_pointer(), b).as_pointer(), |__v| {
            __v.with_mut(std::mem::take)
        });
    assert!(
        ({
            (((*foo.borrow()).a.len() == 2_usize)
                && ((vec_elem!(foo.as_pointer(), a, 1_usize).read()) == 7))
                && ((vec_elem!(foo.as_pointer(), b, 0_usize).read()) == 5)
        })
    );
    ({
        exchange_1(
            field_ref!(foo.as_pointer(), a).as_pointer(),
            v10.as_pointer(),
        )
    });
    assert!(
        ({
            (((*foo.borrow()).a.len() == 1_usize)
                && ((vec_elem!(foo.as_pointer(), a, 0_usize).read()) == 4))
                && ({ (*v10.borrow())[1_usize] } == 7)
        })
    );
    let v12: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let moved: Value<i32> = Rc::new(RefCell::new(5));
    MoveConstructible::push_moved(&v12.as_pointer(), moved.as_pointer());
    assert!(({ ({ (*v12.borrow())[0_usize] } == 5) && ((*moved.borrow()) == 5) }));
    let v13: Value<Vec<Ptr<i32>>> = Rc::new(RefCell::new(Vec::new()));
    let moved_ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((moved.as_pointer())));
    MoveConstructible::push_moved(&v13.as_pointer(), moved_ptr.as_pointer());
    assert!(
        ({
            ((*v13.borrow())[0_usize] == (moved.as_pointer()))
                && ({ (*moved_ptr.borrow()).clone() } == { (moved.as_pointer()) })
        })
    );
    let mut v14: Vec<i32> = Vec::from([1, 2, 3]);
    let __rhs = ((*{
        if 1_usize >= v14.len() {
            panic!("out of bounds access")
        }
        &mut v14[1_usize]
    }) + (*{
        let __n = v14.len() - 1;
        &mut v14[__n]
    }));
    (*{
        if 0_usize >= v14.len() {
            panic!("out of bounds access")
        }
        &mut v14[0_usize]
    }) = __rhs;
    v14[0] += 1;
    assert!(
        (v14[0_usize] == 6)
            && ((*{
                if 2_usize >= v14.len() {
                    panic!("out of bounds access")
                }
                &mut v14[2_usize]
            }) == 3)
    );
    let v15: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3])));
    let front: Ptr<i32> = v15.decay();
    {
        front.with_mut(|__v| *__v = *__v + 1)
    };
    let mut vp: Ptr<Vec<i32>> = (v15.as_pointer());
    let __rhs = ({
        if 0_usize >= (*vp.upgrade().deref()).len() {
            panic!("out of bounds access")
        }
        vp.decay().offset((0_usize) as isize)
    }
    .read());
    {
        let __n = (*vp.upgrade().deref()).len() - 1;
        vp.decay().offset((__n) as isize)
    }
    .write(__rhs);
    let mut last: Ptr<i32> = ({
        let __n = (*vp.upgrade().deref()).len() - 1;
        vp.decay().offset((__n) as isize)
    });
    {
        last.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ (*v15.borrow())[0_usize] } == 2) && ({ (*v15.borrow())[2_usize] } == 3));
    let v16: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3, 4, 5, 6, 7, 8])));
    let mut after_v16: Vec<i32> = Vec::from([0]);
    let inserted: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        let mut __tmp_25 =
            { <RandomAccessIterator<i32>>::from(v16.decay().begin().iter_add(1_isize)) };
        let __a2 = 7;
        (*v16.borrow_mut()).insert(__tmp_25.index(), __a2);
        (__tmp_25).clone()
    }));
    {
        ({ (*inserted.borrow()).iter_deref() }).with_mut(|__v| *__v = *__v + 1)
    };
    let nine: Value<i32> = Rc::new(RefCell::new(9));
    let inserted_copy: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        let mut __tmp_26 = { <RandomAccessIterator<i32>>::from(v16.decay().begin()) };
        let __a2 = copy_constructed(nine.as_pointer());
        (*v16.borrow_mut()).insert(__tmp_26.index(), __a2);
        (__tmp_26).clone()
    }));
    {
        ({ (*inserted_copy.borrow()).iter_deref() }).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (({ (*v16.borrow())[0_usize] } == 10) && ({ (*v16.borrow())[2_usize] } == 8))
            && (after_v16[0_usize] == 0)
    );
    {
        let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
        let longs: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::from([10_i64, 20_i64])));
        let pos: Value<RandomAccessIterator<i64>> = Rc::new(RefCell::new({
            let mut __tmp_27 =
                { <RandomAccessIterator<i64>>::from(longs.decay().begin().iter_add(1_isize)) };
            let start_idx = __tmp_27.index();
            let temp_vec: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
            let __it: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay()));
            let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay().offset((3) as isize)));
            while ConvertibleTo::<bool>::convert_value(
                <Ptr<i32> as WeaklyEqualityComparableWith>::not_equal(
                    LvalueRef::<Const<Ptr<i32>>>::bind(__it.as_pointer()),
                    LvalueRef::<Const<Ptr<i32>>>::bind(__last.as_pointer()),
                ),
            ) {
                let __i = temp_vec.borrow().len();
                temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
                ConstructibleFrom::construct(
                    temp_vec.as_pointer().decay().offset(__i),
                    (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
                );
                __it.borrow_mut().iter_inc();
            }
            longs.as_pointer().with_mut(|v: &mut Vec<i64>| {
                v.splice(
                    start_idx..start_idx,
                    Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
                );
            });
            (__tmp_27).clone()
        }));
        assert!(
            ({
                ((((*longs.borrow()).len() == 5_usize)
                    && ((({ (*pos.borrow()).iter_deref() }).read()) == 1_i64))
                    && ({ (*longs.borrow())[3_usize] } == 3_i64))
                    && ({ (*longs.borrow())[4_usize] } == 20_i64)
            })
        );
        let more: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([4, 5])));
        {
            let mut __tmp_28 = { <RandomAccessIterator<i64>>::from(longs.decay().end()) };
            let start_idx = __tmp_28.index();
            let temp_vec: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
            let __it: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(more.decay().begin()));
            let __last: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(more.decay().end()));
            while ConvertibleTo::<bool>::convert_value(
                <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__last.as_pointer()),
                ),
            ) {
                let __i = temp_vec.borrow().len();
                temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
                ConstructibleFrom::construct(
                    temp_vec.as_pointer().decay().offset(__i),
                    (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
                );
                __it.borrow_mut().iter_inc();
            }
            longs.as_pointer().with_mut(|v: &mut Vec<i64>| {
                v.splice(
                    start_idx..start_idx,
                    Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
                );
            });
            (__tmp_28).clone()
        };
        assert!(
            ({ ((*longs.borrow()).len() == 7_usize) && ({ (*longs.borrow())[6_usize] } == 5_i64) })
        );
        let doubles: Value<Vec<f64>> = Rc::new(RefCell::new(Vec::new()));
        {
            let mut __tmp_29 = { <RandomAccessIterator<f64>>::from(doubles.decay().begin()) };
            let start_idx = __tmp_29.index();
            let temp_vec: Value<Vec<f64>> = Rc::new(RefCell::new(Vec::new()));
            let __it: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay()));
            let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay().offset((2) as isize)));
            while ConvertibleTo::<bool>::convert_value(
                <Ptr<i32> as WeaklyEqualityComparableWith>::not_equal(
                    LvalueRef::<Const<Ptr<i32>>>::bind(__it.as_pointer()),
                    LvalueRef::<Const<Ptr<i32>>>::bind(__last.as_pointer()),
                ),
            ) {
                let __i = temp_vec.borrow().len();
                temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
                ConstructibleFrom::construct(
                    temp_vec.as_pointer().decay().offset(__i),
                    (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
                );
                __it.borrow_mut().iter_inc();
            }
            doubles.as_pointer().with_mut(|v: &mut Vec<f64>| {
                v.splice(
                    start_idx..start_idx,
                    Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
                );
            });
            (__tmp_29).clone()
        };
        assert!(
            ({
                ((*doubles.borrow()).len() == 2_usize)
                    && ({ (*doubles.borrow())[1_usize] } == 2_f64)
            })
        );
        let wrapped: Value<Vec<Wrapped>> = Rc::new(RefCell::new(Vec::new()));
        {
            let mut __tmp_30 = { <RandomAccessIterator<Wrapped>>::from(wrapped.decay().begin()) };
            let start_idx = __tmp_30.index();
            let temp_vec: Value<Vec<Wrapped>> = Rc::new(RefCell::new(Vec::new()));
            let __it: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay()));
            let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay().offset((3) as isize)));
            while ConvertibleTo::<bool>::convert_value(
                <Ptr<i32> as WeaklyEqualityComparableWith>::not_equal(
                    LvalueRef::<Const<Ptr<i32>>>::bind(__it.as_pointer()),
                    LvalueRef::<Const<Ptr<i32>>>::bind(__last.as_pointer()),
                ),
            ) {
                let __i = temp_vec.borrow().len();
                temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
                ConstructibleFrom::construct(
                    temp_vec.as_pointer().decay().offset(__i),
                    (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
                );
                __it.borrow_mut().iter_inc();
            }
            wrapped.as_pointer().with_mut(|v: &mut Vec<Wrapped>| {
                v.splice(
                    start_idx..start_idx,
                    Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
                );
            });
            (__tmp_30).clone()
        };
        assert!(
            ({
                ((*wrapped.borrow()).len() == 3_usize)
                    && ({ { (*wrapped.borrow())[2_usize] }.v } == 3)
            })
        );
        let same: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([7])));
        {
            let mut __tmp_31 = { <RandomAccessIterator<i32>>::from(same.decay().begin()) };
            let start_idx = __tmp_31.index();
            let temp_vec: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
            let __it: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(more.decay().begin()));
            let __last: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(more.decay().end()));
            while ConvertibleTo::<bool>::convert_value(
                <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__last.as_pointer()),
                ),
            ) {
                let __i = temp_vec.borrow().len();
                temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
                ConstructibleFrom::construct(
                    temp_vec.as_pointer().decay().offset(__i),
                    (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
                );
                __it.borrow_mut().iter_inc();
            }
            same.as_pointer().with_mut(|v: &mut Vec<i32>| {
                v.splice(
                    start_idx..start_idx,
                    Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
                );
            });
            (__tmp_31).clone()
        };
        assert!(
            ({
                (((*same.borrow()).len() == 3_usize) && ({ (*same.borrow())[0_usize] } == 4))
                    && ({ (*same.borrow())[2_usize] } == 7)
            })
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
