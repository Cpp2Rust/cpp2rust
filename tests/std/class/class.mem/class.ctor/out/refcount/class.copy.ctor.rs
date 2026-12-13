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
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise)]
#[memberwise(move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    #[offset(0)]
    pub value: i32,
}
impl p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
}
pub fn pass_0(
    object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    let object: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
        Rc::new(RefCell::new(object));
    return {
        let __v: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        <p11_defaulted_move_constructor_is_trivial_MoveOnly as MoveConstructible>::move_constructor(
            __v.as_pointer(),
            RvalueRef::bind(object.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn test_1() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = ({
        pass_0({
            let __v: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_1(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((result.value == 7));
}
pub fn read_by_value_2(it: ParameterObject<RandomAccessIterator<i32>>) -> i32 {
    let it = it.as_pointer();
    return (({
        let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Indirection::indirection(__r.as_pointer(), ((it).clone()).bind_lvalue_const());
        Rc::try_unwrap(__r).ok().unwrap().into_inner()
    })
    .as_pointer()
    .read());
}
pub fn test_3() {
    temporary!(__tmp_0: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
    let source: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        temporary!(__tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
        3,
    )));
    let moved: Value<CxxInitializerList<i32>> =
        Rc::new(RefCell::new((*source.borrow_mut()).clone()));
    assert!((CxxInitializerList::size((moved.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!((CxxInitializerList::size((source.as_pointer()).bind_lvalue_const()) == 3_usize));
    object!(values, (CxxVector<i32>), |values| Constructor::constructor(
        (values.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it.clone())
        .write(CxxVector::begin((values.as_pointer()).bind_lvalue())));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    MoveConstructible::move_constructor(
                        (__tmp_1.as_pointer()),
                        (it.as_pointer()).bind_rvalue()
                    )
                );
                read_by_value_2(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 7)
        )
    };
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            Rc::try_unwrap(__r).ok().unwrap().into_inner()
        })
        .as_pointer()
        .read())
            == 7)
    );
    object!(moved_it, (RandomAccessIterator<i32>), |moved_it| {
        MoveConstructible::move_constructor((moved_it.clone()), (it.as_pointer()).bind_rvalue())
    });
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(
                __r.as_pointer(),
                (moved_it.as_pointer()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__r).ok().unwrap().into_inner()
        })
        .as_pointer()
        .read())
            == 7)
    );
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            Rc::try_unwrap(__r).ok().unwrap().into_inner()
        })
        .as_pointer()
        .read())
            == 7)
    );
}
thread_local!(
    pub static copies_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p14_array_member_copied_elementwise_S >>)]
#[byte_size(4)]
pub struct p14_array_member_copied_elementwise_S {
    #[offset(0)]
    pub value: i32,
}
impl p14_array_member_copied_elementwise_S {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p14_array_member_copied_elementwise_S>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write((other.with(|__s| __s.value) + 100));
        (*copies_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(
    TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, Swappable,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[byte_size(8)]
pub struct p14_array_member_copied_elementwise_WithArray {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub items: Box<[p14_array_member_copied_elementwise_S]>,
}
impl p14_array_member_copied_elementwise_WithArray {}
#[derive(
    TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, Swappable,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[byte_size(16)]
pub struct p14_array_member_copied_elementwise_WithGrid {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2, 2)]
    pub grid: Box<[Box<[p14_array_member_copied_elementwise_S]>]>,
}
impl p14_array_member_copied_elementwise_WithGrid {}
pub fn pass_through_5(
    __return: Ptr<p14_array_member_copied_elementwise_WithArray>,
    holder: ParameterObject<p14_array_member_copied_elementwise_WithArray>,
) {
    let holder = holder.as_pointer();
    <p14_array_member_copied_elementwise_WithArray as MoveConstructible>::move_constructor(
        __return.clone(),
        RvalueRef::bind((holder).clone()),
    );
    return;
}
pub fn test_6() {
    object!(
        source,
        (p14_array_member_copied_elementwise_WithArray),
        |source| {
            {
                p14_array_member_copied_elementwise_S::constructor_1(
                    field_ptr!(source.clone(), items).decay().offset(0),
                    1,
                );
                p14_array_member_copied_elementwise_S::constructor_1(
                    field_ptr!(source.clone(), items).decay().offset(1),
                    2,
                );
            };
        }
    );
    object!(
        copy,
        (p14_array_member_copied_elementwise_WithArray),
        |copy| {
            <p14_array_member_copied_elementwise_WithArray as CopyConstructible>::copy_constructor(
                copy.clone(),
                LvalueRef::bind(source.as_pointer()),
            )
        }
    );
    assert!((array_elem!(copy.as_pointer(), items, 0).with(|__s| __s.value) == 101));
    assert!((array_elem!(copy.as_pointer(), items, 1).with(|__s| __s.value) == 102));
    assert!((array_elem!(source.as_pointer(), items, 0).with(|__s| __s.value) == 1));
    object!(
        grid_source,
        (p14_array_member_copied_elementwise_WithGrid),
        |grid_source| {
            {
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(0)
                            .decay()
                            .offset(0),
                        3,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(0)
                            .decay()
                            .offset(1),
                        4,
                    );
                };
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(1)
                            .decay()
                            .offset(0),
                        5,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        field_ptr!(grid_source.clone(), grid)
                            .decay()
                            .offset(1)
                            .decay()
                            .offset(1),
                        6,
                    );
                };
            };
        }
    );
    object!(
        grid_copy,
        (p14_array_member_copied_elementwise_WithGrid),
        |grid_copy| {
            <p14_array_member_copied_elementwise_WithGrid as CopyConstructible>::copy_constructor(
                grid_copy.clone(),
                LvalueRef::bind(grid_source.as_pointer()),
            )
        }
    );
    assert!(({ (*grid_copy.borrow()).grid[(0) as usize][(1) as usize].value } == 104));
    assert!(({ (*grid_copy.borrow()).grid[(1) as usize][(0) as usize].value } == 105));
    {
        temporary!(__tmp_2: Value<p14_array_member_copied_elementwise_WithArray > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( array_elem!(temporary!(__tmp_2, <p14_array_member_copied_elementwise_WithArray as CopyConstructible>::copy_constructor(__tmp_2.as_pointer(), LvalueRef::bind(source .as_pointer() )) ) , items, 1 ) .with(|__s| __s . value ) == 102 ) )
    };
    assert!((copies_4.with(|rc| *rc.borrow()) == 8));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_3() });
    ({ test_6() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_4.with(|_| ());
}
