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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_Counted_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_Counted_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<Counted> {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<Counted>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        return <CxxAllocator<Counted> as Cpp17Allocator>::allocate(
            (a.as_pointer()).bind_lvalue(),
            (n),
        );
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<Counted>, mut n: usize) {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<Counted>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        <CxxAllocator<Counted> as Cpp17Allocator>::deallocate(
            (a.as_pointer()).bind_lvalue(),
            ((p).clone()),
            (n),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_Counted_ {
    fn default() -> Self {
        { Alloc_Counted_ { id: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_long_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_long_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i64> {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<i64>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        return <CxxAllocator<i64> as Cpp17Allocator>::allocate(
            (a.as_pointer()).bind_lvalue(),
            (n),
        );
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i64>, mut n: usize) {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<i64>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        <CxxAllocator<i64> as Cpp17Allocator>::deallocate(
            (a.as_pointer()).bind_lvalue(),
            ((p).clone()),
            (n),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_long_ {
    fn default() -> Self {
        { Alloc_long_ { id: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        return <CxxAllocator<i32> as Cpp17Allocator>::allocate(
            (a.as_pointer()).bind_lvalue(),
            (n),
        );
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
            (a.as_pointer()).bind_lvalue(),
            ((p).clone()),
            (n),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_int_ {
    fn default() -> Self {
        { Alloc_int_ { id: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_int_ptr_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_int_ptr_ {
    fn default() -> Self {
        { Alloc_int_ptr_ { id: 0 } }
    }
}
thread_local!(
    pub static defaults_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static destroyed_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(7);
        (*defaults_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Counted>>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<Counted>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        field!(other, v).write(0);
        (*moves_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn reset_4() {
    defaults_0.with(|rc| {
        *rc.borrow_mut() = {
            copies_1.with(|rc| {
                *rc.borrow_mut() = {
                    moves_2.with(|rc| {
                        *rc.borrow_mut() = {
                            destroyed_3.with(|rc| *rc.borrow_mut() = 0);
                            destroyed_3.with(|rc| *rc.borrow())
                        }
                    });
                    moves_2.with(|rc| *rc.borrow())
                }
            });
            copies_1.with(|rc| *rc.borrow())
        }
    });
}
pub fn test_5() {
    ({ reset_4() });
    object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
        Constructor::construct((v.clone()), ((2_usize),))
    });
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 2) && (copies_1.with(|rc| *rc.borrow()) == 0))
            && (moves_2.with(|rc| *rc.borrow()) == 0))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v) == 7)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).with(|__s| __s.v)
                == 7))
    );
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (8_usize));
    ({ reset_4() });
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (3_usize));
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 1) && (copies_1.with(|rc| *rc.borrow()) == 0))
            && (moves_2.with(|rc| *rc.borrow()) == 0))
    );
    object!(c, Counted::constructor_1());
    (*c.borrow_mut()).v = 5;
    ({ reset_4() });
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (c.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 0) && (copies_1.with(|rc| *rc.borrow()) == 1))
            && (moves_2.with(|rc| *rc.borrow()) == 0))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).with(|__s| __s.v) == 5)
            && ({ (*c.borrow()).v } == 5))
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        (c.as_pointer()).bind_rvalue(),
    );
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 0) && (copies_1.with(|rc| *rc.borrow()) == 1))
            && (moves_2.with(|rc| *rc.borrow()) == 1))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).with(|__s| __s.v) == 5)
            && ({ (*c.borrow()).v } == 0))
    );
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    object!(w, (CxxVector<i64, Alloc_long_>), |w| {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((w.clone()), ());
            let __pos: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(CxxVector::end((w.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (w.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_0 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_1 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (w.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (__tmp_2.as_pointer()),
                        ((temporary!(
                            __tmp_3,
                            (__tmp_3.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(src.decay().offset((2) as isize)))).as_pointer())
                    .bind_parameter_object(),
            ));
        }
    };
    assert!(
        ((((CxxVector::size((w.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1_i64))
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2_i64))
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (4_usize)).read()) == 3_i64))
    );
}
pub fn test_6() {
    {
        object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
            Constructor::construct((v.clone()), ((3_usize),))
        });
        ({ reset_4() });
        CxxVector::pop_back((v.as_pointer()).bind_lvalue());
        assert!((destroyed_3.with(|rc| *rc.borrow()) == 1));
        CxxVector::resize((v.as_pointer()).bind_lvalue(), (1_usize));
        assert!((destroyed_3.with(|rc| *rc.borrow()) == 2));
    }
    assert!((destroyed_3.with(|rc| *rc.borrow()) == 3));
}
pub fn test_7() {
    let a: Value<Alloc_int_> = Rc::new(RefCell::new(<Alloc_int_>::default()));
    assert!(
        (<Alloc_int_ as AllocatorTraits>::max_size((a.as_pointer()).bind_lvalue_const())
            == (((-1_i32 as usize) as u64).wrapping_div((::std::mem::size_of::<i32>() as u64))
                as usize))
    );
}
pub fn test_8() {
    let a: Value<Alloc_int_> = Rc::new(RefCell::new(<Alloc_int_>::default()));
    (*a.borrow_mut()).id = 3;
    object!(b, (Alloc_int_), |b| {
        <Alloc_int_ as AllocatorTraits>::select_on_container_copy_construction(
            (b.clone()),
            (a.as_pointer()).bind_lvalue_const(),
        )
    });
    assert!(({ (*b.borrow()).id } == 3));
    object!(v, (CxxVector<i32, Alloc_int_>), |v| Constructor::construct(
        (v.clone()),
        ((a.as_pointer()).bind_lvalue_const(),)
    ));
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(u, (CxxVector<i32, Alloc_int_>), |u| Constructor::construct(
        (u.clone()),
        ((v.as_pointer()).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_4: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_4,
                Constructor::construct(
                    (__tmp_4.as_pointer()),
                    (CxxVector::get_allocator(
                        (u.as_pointer()).bind_lvalue_const()
                    ),)
                )
            )
            .with(|__s| __s.id)
                == 3)
        )
    };
    assert!(
        ((CxxVector::size((u.as_pointer()).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((u.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
    );
}
thread_local!(
    pub static allocator_constructed_9: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static allocator_destroyed_10: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct FullAlloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl FullAlloc_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        p.delete();
    }
    pub fn construct(this: LvalueRef<Self>, mut p: Ptr<i32>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        (*allocator_constructed_9.with(Value::clone).borrow_mut()).prefix_inc();
        p.write((value.read()));
    }
    pub fn destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        (*allocator_destroyed_10.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return 100_usize;
    }
    pub fn select_on_container_copy_construction(this: LvalueRef<Const<Self>>) -> FullAlloc_int_ {
        let this = this.as_pointer();
        let mut a: FullAlloc_int_ = <FullAlloc_int_>::default();
        a.id = (this.with(|__s| __s.id) + 1);
        return a;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for FullAlloc_int_ {
    fn default() -> Self {
        { FullAlloc_int_ { id: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct FullAlloc_int_ptr_ {
    #[offset(0)]
    pub id: i32,
}
impl FullAlloc_int_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for FullAlloc_int_ptr_ {
    fn default() -> Self {
        { FullAlloc_int_ptr_ { id: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_construct_member_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p6_construct_member_Input {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.p.clone()));
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<p6_construct_member_Input> {
        let this = this.as_pointer();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> p6_construct_member_Input {
        let this = this.as_pointer();
        let mut old: p6_construct_member_Input = (*this.upgrade().deref()).clone();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p6_construct_member_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p6_construct_member_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } != { other.with(|__s| __s.p.clone()) });
    }
}
impl IteratorTraits for p6_construct_member_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = Ptr<i32>;
    type IteratorCategory = InputIteratorTag;
}
pub fn test_11() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v.clone()), ())
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (2_usize));
    allocator_constructed_9.with(|rc| *rc.borrow_mut() = 0);
    let x: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (x.as_pointer()).bind_lvalue_const(),
    );
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 5));
    assert!((allocator_constructed_9.with(|rc| *rc.borrow()) == 1));
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    allocator_constructed_9.with(|rc| *rc.borrow_mut() = 0);
    object!(w, (CxxVector<i32, FullAlloc_int_>), |w| {
        temporary!(__tmp_5: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((w.clone()), ());
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((w.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (w.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_5 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_6 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::size((w.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3))
    );
    assert!((allocator_constructed_9.with(|rc| *rc.borrow()) == 3));
    CxxVector::reserve((w.as_pointer()).bind_lvalue(), (8_usize));
    allocator_constructed_9.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (w.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_7,
                    Constructor::construct(
                        (__tmp_7.as_pointer()),
                        ((temporary!(
                            __tmp_8,
                            (__tmp_8.as_pointer())
                                .write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(src.decay().offset((2) as isize)))).as_pointer())
                    .bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((CxxVector::size((w.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (3_usize)).read()) == 1))
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (4_usize)).read()) == 2))
    );
    assert!((allocator_constructed_9.with(|rc| *rc.borrow()) == 2));
    allocator_constructed_9.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (w.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (__tmp_9.as_pointer()),
                        ((temporary!(
                            __tmp_10,
                            (__tmp_10.as_pointer())
                                .write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(p6_construct_member_Input { p: src.decay() })))
                    .as_pointer())
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(p6_construct_member_Input {
                    p: src.decay().offset((3) as isize),
                })))
                .as_pointer())
                .bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((CxxVector::size((w.as_pointer()).bind_lvalue_const()) == 8_usize)
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (5_usize)).read()) == 1))
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (7_usize)).read()) == 3))
    );
    assert!((allocator_constructed_9.with(|rc| *rc.borrow()) == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p6_construct_member_not_constructible_Point {
    #[offset(0)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_
{}
impl p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<p6_construct_member_not_constructible_Point> {
        let this = this.as_pointer();
        return Ptr::alloc_array(
            (0..n)
                .map(|_| <p6_construct_member_not_constructible_Point>::default())
                .collect::<Box<[p6_construct_member_not_constructible_Point]>>(),
        );
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<p6_construct_member_not_constructible_Point>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        p.delete();
    }
    pub fn construct(
        this: LvalueRef<Self>,
        mut p: Ptr<p6_construct_member_not_constructible_Point>,
        mut x: i32,
    ) {
        let this = this.as_pointer();
        field!(p, x).write(x);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p6_construct_member_not_constructible_PointAlloc_int_ptr_ {}
pub fn test_12() {
    const _: () = assert!(true, "!std::is_constructible<Point, int &>::value");;
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    object!(v, (CxxVector<p6_construct_member_not_constructible_Point, p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_> ), |v| { temporary!(__tmp_11: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{Constructor::construct((v.clone()), ()); let __pos: Value<RandomAccessIterator<p6_construct_member_not_constructible_Point >> = Rc::new(RefCell::new(CxxVector::end((v.clone()).bind_lvalue()))); CxxVector::insert_iterators( (v.clone()).bind_lvalue(), ParameterObject::bind(__pos.as_pointer()), (temporary!(__tmp_11 = Rc::new(RefCell::new(src .decay() )))).bind_parameter_object(), (temporary!(__tmp_12 = Rc::new(RefCell::new(src .decay() . offset ( ( 3 ) as isize ) )))).bind_parameter_object(), );}  });
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.x) == 1)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).with(|__s| __s.x)
                == 2))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).with(|__s| __s.x)
                == 3))
    );
    let p: Value<p6_construct_member_not_constructible_Point> = Rc::new(RefCell::new(
        <p6_construct_member_not_constructible_Point>::default(),
    ));
    (*p.borrow_mut()).x = 4;
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (p.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.x)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).with(|__s| __s.x)
                == 4))
    );
}
pub fn test_13() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v.clone()), ())
    });
    let x: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (x.as_pointer()).bind_lvalue_const(),
    );
    allocator_destroyed_10.with(|rc| *rc.borrow_mut() = 0);
    CxxVector::pop_back((v.as_pointer()).bind_lvalue());
    assert!((allocator_destroyed_10.with(|rc| *rc.borrow()) == 1));
}
pub fn test_14() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v.clone()), ())
    });
    assert!((CxxVector::max_size((v.as_pointer()).bind_lvalue_const()) == 100_usize));
}
pub fn test_15() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v.clone()), ())
    });
    object!(u, (CxxVector<i32, FullAlloc_int_>), |u| {
        Constructor::construct((u.clone()), ((v.as_pointer()).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_13: Value<FullAlloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    (__tmp_13.as_pointer()),
                    (CxxVector::get_allocator(
                        (u.as_pointer()).bind_lvalue_const()
                    ),)
                )
            )
            .with(|__s| __s.id)
                == 1)
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_11() });
    ({ test_12() });
    ({ test_13() });
    ({ test_14() });
    ({ test_15() });
    return 0;
}
impl Cpp17AllocatorDestroy<Counted> for Alloc_Counted_ {}
impl Cpp17Allocator for Alloc_Counted_ {
    type ValueType = Counted;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<Counted> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<Counted>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<()> for Alloc_Counted_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorDestroy<i64> for Alloc_long_ {}
impl Cpp17Allocator for Alloc_long_ {
    type ValueType = i64;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i64> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i64>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17AllocatorConstruct<i64, (LvalueRef<i32>,)> for Alloc_long_ {
    fn construct_at(__return: Ptr<i64>, a: LvalueRef<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write(((args.read()) as i64));
    }
}
impl Constructor<()> for Alloc_long_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17Allocator for Alloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17AllocatorDestroy<i32> for Alloc_int_ {}
impl Cpp17AllocatorDestroy<i32> for FullAlloc_int_ {
    fn destroy(a: LvalueRef<Self>, p: Ptr<i32>) {
        let a = a.as_pointer();
        &({ Self::destroy(LvalueRef::bind((a).clone()), (p).clone()) });
    }
}
impl Cpp17Allocator for FullAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = a.as_pointer();
        ({ Self::max_size(LvalueRef::bind((a).clone())) })
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        __return
            .write(({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) }));
    }
}
impl Constructor<()> for FullAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<i32>,)> for FullAlloc_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorDestroy<p6_construct_member_not_constructible_Point > for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { }
impl Cpp17Allocator for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { type ValueType = p6_construct_member_not_constructible_Point ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = TrueType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< p6_construct_member_not_constructible_Point > { let a = a.as_pointer(); ( { Self :: allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< p6_construct_member_not_constructible_Point > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self :: deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} }
impl Cpp17AllocatorConstruct<p6_construct_member_not_constructible_Point , (LvalueRef<i32 >,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { fn construct ( a: LvalueRef<Self >, p: Ptr< p6_construct_member_not_constructible_Point > , __args: (LvalueRef<i32 >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); & ( ( { Self :: construct ( LvalueRef::bind((a ).clone()) , (p ).clone() , (args.read()) , ) } ) ) ;
} }
impl Constructor<()> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Cpp17AllocatorConstruct<Counted, ()> for Alloc_Counted_ {
    fn construct_at(__return: Ptr<Counted>, a: LvalueRef<Self>, __args: ()) {
        let () = __args;
        let a = a.as_pointer();
        Counted::constructor_1(__return.clone());
    }
}
impl Cpp17AllocatorConstruct<Counted, (RvalueRef<Counted>,)> for Alloc_Counted_ {
    fn construct_at(__return: Ptr<Counted>, a: LvalueRef<Self>, __args: (RvalueRef<Counted>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        Counted::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Cpp17AllocatorConstruct<Counted, (LvalueRef<Const<Counted>>,)> for Alloc_Counted_ {
    fn construct_at(
        __return: Ptr<Counted>,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<Counted>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        Counted::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Cpp17AllocatorConstruct<i64, (RvalueRef<i64>,)> for Alloc_long_ {
    fn construct_at(__return: Ptr<i64>, a: LvalueRef<Self>, __args: (RvalueRef<i64>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for Alloc_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for Alloc_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for FullAlloc_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for FullAlloc_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Swappable for p6_construct_member_Input {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p6_construct_member_Input {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p6_construct_member_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_2(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p6_construct_member_Input {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_3(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Cpp17AllocatorConstruct<p6_construct_member_not_constructible_Point , (RvalueRef<p6_construct_member_not_constructible_Point >,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { fn construct_at ( __return: Ptr< p6_construct_member_not_constructible_Point > , a: LvalueRef<Self >, __args: (RvalueRef<p6_construct_member_not_constructible_Point >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Cpp17AllocatorConstruct<p6_construct_member_not_constructible_Point , (LvalueRef<Const<p6_construct_member_not_constructible_Point >>,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { fn construct_at ( __return: Ptr< p6_construct_member_not_constructible_Point > , a: LvalueRef<Self >, __args: (LvalueRef<Const<p6_construct_member_not_constructible_Point >>,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for FullAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_Counted_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for Counted {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Counted::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Counted::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Counted::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_long_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p6_construct_member_Input
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p6_construct_member_Input
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for p6_construct_member_not_constructible_Point {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p6_construct_member_not_constructible_Point {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for FullAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_Counted_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_long_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p6_construct_member_Input {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for p6_construct_member_Input {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = defaults_0.with(|_| ());
    let _ = copies_1.with(|_| ());
    let _ = moves_2.with(|_| ());
    let _ = destroyed_3.with(|_| ());
    let _ = allocator_constructed_9.with(|_| ());
    let _ = allocator_destroyed_10.with(|_| ());
}
