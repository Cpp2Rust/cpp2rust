extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(mut p: Ptr<i32>, mut v: i32) {
    p.write(v);
}
pub fn inc_1(r: LvalueRef<i32>) {
    let r = r.as_pointer();
    r.with_mut(|__v| {
        __v.prefix_inc();
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn total_2(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = v.const_cast();
    let mut s: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*v.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*v.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read());
            s += x;
        }
    }
    return s;
}
pub fn sum_3(mut arr: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(arr, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn countdown_4(mut n: i32, mut step: i32) -> i32 {
    let mut steps: i32 = 0;
    'loop_: while (n > 0) {
        n -= step;
        steps.postfix_inc();
    }
    return steps;
}
pub trait Shape {
    fn scale(&mut self, factor: i32) -> i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct Square {
    #[offset(8)]
    pub side: i32,
}
impl Square {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, side).write(2);
    }
}
thread_local!(
    pub static destroyed_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Digit {
    #[offset(0)]
    pub value: i32,
}
impl Digit {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Digit>>) {
        let o = o.const_cast();
        field!(this, value).write(o.with(|__s| __s.value));
    }
}
impl Destructible for Digit {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        destroyed_5.with(|rc| {
            *rc.borrow_mut() =
                ((destroyed_5.with(|rc| *rc.borrow()) * 10) + this.with(|__s| __s.value))
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Position {
    #[offset(0)]
    #[byte_size(8)]
    pub in_: Ptr<CxxVector<Position>>,
    #[offset(8)]
    pub index: i32,
}
impl Position {
    pub fn constructor_1(this: Ptr<Self>, mut v: Ptr<CxxVector<Position>>) {
        field!(this, in_).write((v).clone());
        field!(this, index).write(-1_i32);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Position>>) {
        let o = o.const_cast();
        field!(this, in_).write(o.with(|__s| __s.in_.clone()));
        field!(this, index)
            .write((((*o.with(|__s| __s.in_.clone()).upgrade().deref()).size()) as i32));
    }
}
pub fn local_vectors_6(mut first: bool) {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));
    {
        let mut __tmp_0 = { ((((v).size()) as i32) + 1) };
        CxxVector::push_back((&mut v), (__tmp_0))
    };
    {
        let mut __tmp_1 = { (((v).element((0_usize)).read()) + ((v).back().read())) };
        CxxVector::push_back((&mut v), (__tmp_1))
    };
    {
        let mut __tmp_2 = { ((v).size()).wrapping_mul(2_usize) };
        let mut __tmp_3 = { ((v).element((1_usize)).read()) };
        CxxVector::resize_value((&mut v), (__tmp_2), (__tmp_3))
    };
    assert!(
        (((((v).size() == 4_usize) && (((v).element((0_usize)).read()) == 1))
            && (((v).element((1_usize)).read()) == 2))
            && (((v).element((3_usize)).read()) == 2))
    );
    assert!(
        (({
            let mut __tmp_4 = {
                ({
                    CxxVector::push_back((&mut v), (5));
                    4
                } as usize)
            };
            (v).element((__tmp_4))
        }
        .read())
            == 5)
    );
    assert!(
        ((({
            let mut __tmp_5 = {
                ({
                    CxxVector::pop_back((&mut v));
                    1
                } as usize)
            };
            (v).at((__tmp_5))
        }
        .read())
            == 2)
            && ((v).size() == 4_usize))
    );
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_6 = {
                ((match (
                    temporary!(__tmp_8, {
                        let __it = (temporary!(__tmp_9 = Rc::new(RefCell::new((v).begin()))))
                            .bind_parameter_object();
                        let __last = (temporary!(__tmp_10 = Rc::new(RefCell::new((v).end()))))
                            .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_8.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<i32>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <i32 as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_8.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }),
                    (Rc::new(RefCell::new((v).begin()))).as_pointer(),
                ) {
                    (__tmp_7, __tmp_11) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_7).clone()).bind_lvalue_const(),
                            ((__tmp_11).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as usize)
            };
            CxxVector::resize((&mut v), (__tmp_6))
        }
    };
    assert!(
        ((((v).size() == 2_usize) && (((v).element((0_usize)).read()) == 1))
            && (((v).element((1_usize)).read()) == 2))
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    object!(mut range, (CxxVector<i32>), |range| {
        CxxVector::construct_range(
            (range),
            ((Rc::new(RefCell::new(array.decay()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(array.decay().offset((3) as isize)))).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    let mut sum: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((range).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((range).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                x.with_mut(|__v| *__v = *__v * 2)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((range).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((range).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            sum += x;
        }
    }
    {
        let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((range).begin()));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((range).end()))).as_pointer()).bind_lvalue_const(),
        ) {
            'for_body: {
                sum += ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    assert!((sum == 24));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                object!(mut loop_, (CxxVector<i32>), |loop_| CxxVector::construct(
                    (loop_),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([i,])))).decay()),
                        1
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                ));
                if (i == 1) {
                    break 'for_body;
                }
                CxxVector::push_back((&mut loop_), (i));
                assert!(
                    (((loop_).size() == 2_usize) && (((loop_).element((1_usize)).read()) == i))
                );
            }
            i.prefix_inc();
        }
    }
    object!(erased, (CxxVector<i32>), |erased| CxxVector::construct(
        (erased.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (erased.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    (__tmp_12.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*erased.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (erased.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    (__tmp_13.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*erased.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ({ (((*erased.borrow()).size()) as i32) }),
        )
    };
    assert!(
        ({
            (((*erased.borrow()).size() == 3_usize)
                && ((({ (*erased.borrow()).element((0_usize)) }).read()) == 2))
                && ((({ (*erased.borrow()).element((2_usize)) }).read()) == 2)
        })
    );
    object!(a, (CxxVector<i32>), |a| CxxVector::construct(
        (a.clone()),
        ((2_usize), (1))
    ));
    object!(b, (CxxVector<i32>), |b| CxxVector::construct(
        (b.clone()),
        ((2_usize), (5))
    ));
    ({
        (*if first {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        }
        .upgrade()
        .deref())
        .at((0_usize))
    })
    .with_mut(|__v| __v.postfix_inc());
    CxxVector::push_back(
        (if first {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        })
        .bind_lvalue(),
        (1),
    );
    assert!(
        ({
            ((*a.borrow()).size() == ((if first { 3 } else { 2 }) as usize))
                && ((({ (*b.borrow()).element((0_usize)) }).read()) == (if first { 5 } else { 6 }))
        })
    );
    object!(captured, (CxxVector<i32>), |captured| CxxVector::construct(
        (captured.clone()),
        ()
    ));
    let add: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: Ptr<CxxVector<i32>> = captured.as_pointer();
        },
        |mut x: i32| {
            CxxVector::push_back(((captured).clone()).bind_lvalue(), (x));
        }
    )));
    ({ (*add.borrow()).call(3) });
    assert!(((({ (*captured.borrow()).back() }).read()) == 3));
}
pub fn destroys_elements_7() {
    object!(boxed, (CxxVector<Digit>), |boxed| CxxVector::construct(
        (boxed.clone()),
        ()
    ));
    CxxVector::reserve((boxed.as_pointer()).bind_lvalue(), (3_usize));
    CxxVector::emplace_back(
        (boxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (boxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(2))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (boxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            ({ Rc::new(RefCell::new(((((*boxed.borrow()).size()) as i32) + 3))) }).as_pointer(),
        ),),
    );
    object!(mut unboxed, (CxxVector<Digit>), |unboxed| {
        CxxVector::construct((unboxed), ())
    });
    CxxVector::reserve((&mut unboxed), (1_usize));
    CxxVector::emplace_back(
        (&mut unboxed),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(7))).as_pointer(),
        ),),
    );
}
pub fn copies_while_pushing_8() {
    object!(v, (CxxVector<Position>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (2_usize));
    object!(p, Position::constructor_1((v.as_pointer())));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (p.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (p.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((({ (*v.borrow()).element((0_usize)) }).with(|__s| __s.index) == 0)
            && (({ (*v.borrow()).element((1_usize)) }).with(|__s| __s.index) == 1))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut plain: i32 = 1;
    plain += 2;
    plain.postfix_inc();
    assert!((plain == 4));
    let mut typed: i32 = (plain + 1);
    assert!((typed == 5));
    let addr: Value<i32> = Rc::new(RefCell::new(0));
    ({ set_0((addr.as_pointer()), 5) });
    assert!(({ ((*addr.borrow()) == 5) }));
    let ref_: Value<i32> = Rc::new(RefCell::new(1));
    ({ inc_1(LvalueRef::bind(ref_.as_pointer())) });
    let alias: Ptr<i32> = ref_.as_pointer();
    alias.with_mut(|__v| __v.postfix_inc());
    assert!(({ ((*ref_.borrow()) == 3) }));
    let captured: Value<i32> = Rc::new(RefCell::new(7));
    let get: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: Ptr<i32> = captured.as_pointer();
        },
        || -> i32 {
            return (captured.read());
        }
    )));
    (*captured.borrow_mut()) = 8;
    assert!(({ (({ (*get.borrow()).call() }) == 8) }));
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    arr[(0) as usize] = (arr[(3) as usize] * 2);
    arr[(1) as usize].postfix_inc();
    assert!(((arr[(0) as usize] + arr[(1) as usize]) == 11));
    let elem: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    ({ set_0((elem.decay().offset(1)), 6) });
    assert!(({ ((*elem.borrow())[(1) as usize] == 6) }));
    let decayed: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    assert!((({ sum_3(decayed.decay(), 3,) }) == 6));
    let elem_ref: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 1])));
    ({ inc_1(LvalueRef::bind(elem_ref.decay().offset(0))) });
    assert!(({ ((*elem_ref.borrow())[(0) as usize] == 2) }));
    let mut p: Ptr<i32> = (addr.as_pointer());
    p = (elem.decay().offset(0));
    p.write(9);
    assert!(({ ((*elem.borrow())[(0) as usize] == 9) }));
    let mut str: [i8; 8] = b"abc\0\0\0\0\0".map(i8::from_byte);
    str[(0) as usize] = ('x' as i8);
    assert!(
        (((str[(0) as usize] as i32) == (('x' as i8) as i32))
            && ((str[(3) as usize] as i32) == (('\0' as i8) as i32)))
    );
    let mut zeros: [f64; 16] = [0_f64; 16];
    zeros[(15) as usize] = 1.5_f64;
    assert!(((zeros[(0) as usize] == 0_f64) && (zeros[(15) as usize] == 1.5_f64)));
    assert!((({ countdown_4(10, 1,) }) == 10));
    assert!((({ countdown_4(10, 3,) }) == 4));
    let mut init: i32 = 3;
    let mut pair: Pair = Pair {
        first: init,
        second: (init + 1),
    };
    let mut heap: Ptr<Pair> = Ptr::alloc(Pair {
        first: init,
        second: init,
    });
    assert!(((pair.second == 4) && (heap.with(|__s| __s.first) == 3)));
    heap.delete();
    object!(mut vec_, (CxxVector<i32>), |vec_| CxxVector::construct(
        (vec_),
        ((3_usize), (1))
    ));
    let mut four: i32 = 4;
    CxxVector::push_back((&mut vec_), (four));
    let __rhs = (((vec_).element((3_usize)).read()) + 1);
    (vec_).element((0_usize)).write(__rhs);
    (vec_).element((1_usize)).with_mut(|__v| __v.postfix_inc());
    assert!(
        ((((vec_).size() == 4_usize) && (((vec_).element((0_usize)).read()) == 5))
            && (((vec_).element((1_usize)).read()) == 2))
    );
    let mut high: i32 = 3;
    let mut low: i32 = libcc2rs::min((high), (2));
    assert!((low == 2));
    object!(by_ref, (CxxVector<i32>), |by_ref| CxxVector::construct(
        (by_ref.clone()),
        ((2_usize), (3))
    ));
    assert!((({ total_2(LvalueRef::bind(by_ref.as_pointer()),) }) == 6));
    object!(mut elem_ptr, (CxxVector<i32>), |elem_ptr| {
        CxxVector::construct((elem_ptr), ((2_usize), (0)))
    });
    ({ set_0(((elem_ptr).element((1_usize))), 7) });
    assert!((((elem_ptr).element((1_usize)).read()) == 7));
    object!(mut data, (CxxVector<i32>), |data| CxxVector::construct(
        (data),
        ((2_usize), (0))
    ));
    ({ set_0((data).data(), 8) });
    assert!((((data).element((0_usize)).read()) == 8));
    ({ local_vectors_6(true) });
    ({ local_vectors_6(false) });
    ({ destroys_elements_7() });
    assert!(
        ((destroyed_5.with(|rc| *rc.borrow()) == 7125)
            || (destroyed_5.with(|rc| *rc.borrow()) == 7521))
    );
    ({ copies_while_pushing_8() });
    object!(square, Square::constructor_1());
    let mut shape: PtrDyn<dyn Shape> = (square.as_pointer()).to_dyn::<dyn Shape>(|w| w);
    assert!((({ (*shape.upgrade().deref_mut()).scale(3,) }) == 6));
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Digit {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Digit::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Digit {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Digit::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Digit {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Digit::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Position {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Position::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Position {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Position::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Shape for Square {
    fn scale(&mut self, mut factor: i32) -> i32 {
        return (factor * { self.side });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_5.with(|_| ());
}
