#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub value: i32,
}
impl p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p11_defaulted_move_constructor_is_trivial_MoveOnly>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p11_defaulted_move_constructor_is_trivial_MoveOnly);
        (&raw mut (*this).value).write((*_a0).value);
    }
}
pub unsafe fn pass_0(
    mut object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    return {
        let mut __v: p11_defaulted_move_constructor_is_trivial_MoveOnly =
            ZeroInitialization::zero_init();
        p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_3(
            &raw mut __v,
            RvalueRef::bind(&mut object),
        );
        __v
    };
}
pub unsafe fn test_1() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = pass_0({
        let mut __v: p11_defaulted_move_constructor_is_trivial_MoveOnly =
            ZeroInitialization::zero_init();
        p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_1(&raw mut __v, 7);
        __v
    });
    assert!(((result.value) == (7)));
}
pub unsafe fn read_by_value_2(it: ParameterObject<RandomAccessIterator<i32>>) -> i32 {
    let it = (it.as_ptr() as *mut RandomAccessIterator<i32>);
    return (*((Indirection::indirection((it).bind_lvalue_const())).as_ptr() as *mut i32));
}
pub unsafe fn test_3() {
    temporary!(__tmp_0: [ i32 ; 3] = ZeroInitialization::zero_init());
    let mut source: CxxInitializerList<i32> =
        CxxInitializerList::new((temporary!(__tmp_0 = [1, 2, 3,]) as *const i32), 3);
    object!(moved, (CxxInitializerList<i32>), |moved| {
        Constructor::construct((moved), ((&mut source).bind_rvalue(),))
    });
    assert!(((CxxInitializerList::size((&mut moved).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxInitializerList::size((&mut source).bind_lvalue_const())) == (3_usize)));
    object!(values, (CxxVector<i32>), |values| Constructor::construct(
        (values),
        (
            (&mut (CxxInitializerList::new((&mut ([7, 8,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&mut values).bind_lvalue())));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    Constructor::construct((&raw mut __tmp_1), ((&mut it).bind_rvalue(),))
                );
                read_by_value_2(ParameterObject::bind(&mut __tmp_1))
            }) == (7))
        )
    };
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (7))
    );
    object!(moved_it, (RandomAccessIterator<i32>), |moved_it| {
        Constructor::construct((moved_it), ((&mut it).bind_rvalue(),))
    });
    assert!(
        ((*((Indirection::indirection((&mut moved_it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (7))
    );
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (7))
    );
}
pub static mut copies_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p14_array_member_copied_elementwise_S {
    pub value: i32,
}
impl p14_array_member_copied_elementwise_S {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p14_array_member_copied_elementwise_S>>,
    ) {
        let other = (other.as_ptr() as *const p14_array_member_copied_elementwise_S);
        (&raw mut (*this).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_4)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p14_array_member_copied_elementwise_WithArray {
    pub items: [p14_array_member_copied_elementwise_S; 2],
}
impl p14_array_member_copied_elementwise_WithArray {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p14_array_member_copied_elementwise_WithArray>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p14_array_member_copied_elementwise_WithArray);
        for __tmp_2 in 0..2 {
            p14_array_member_copied_elementwise_S::constructor_2(
                &raw mut (*&raw mut (*this).items)[__tmp_2],
                LvalueRef::bind(&(*_a0).items[(__tmp_2)]),
            );
        }
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p14_array_member_copied_elementwise_WithArray>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p14_array_member_copied_elementwise_WithArray);
        for __tmp_3 in 0..2 {
            p14_array_member_copied_elementwise_S::constructor_2(
                &raw mut (*&raw mut (*this).items)[__tmp_3],
                LvalueRef::bind(&(*_a0).items[(__tmp_3)]),
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p14_array_member_copied_elementwise_WithGrid {
    pub grid: [[p14_array_member_copied_elementwise_S; 2]; 2],
}
impl p14_array_member_copied_elementwise_WithGrid {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p14_array_member_copied_elementwise_WithGrid>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p14_array_member_copied_elementwise_WithGrid);
        for __tmp_4 in 0..2 {
            for __tmp_5 in 0..2 {
                p14_array_member_copied_elementwise_S::constructor_2(
                    &raw mut (*&raw mut (*&raw mut (*this).grid)[__tmp_4])[__tmp_5],
                    LvalueRef::bind(&(*_a0).grid[(__tmp_4)][(__tmp_5)]),
                );
            }
        }
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p14_array_member_copied_elementwise_WithGrid>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p14_array_member_copied_elementwise_WithGrid);
        for __tmp_6 in 0..2 {
            for __tmp_7 in 0..2 {
                p14_array_member_copied_elementwise_S::constructor_2(
                    &raw mut (*&raw mut (*&raw mut (*this).grid)[__tmp_6])[__tmp_7],
                    LvalueRef::bind(&(*_a0).grid[(__tmp_6)][(__tmp_7)]),
                );
            }
        }
    }
}
pub unsafe fn pass_through_5(
    __return: *mut p14_array_member_copied_elementwise_WithArray,
    holder: ParameterObject<p14_array_member_copied_elementwise_WithArray>,
) {
    let holder = (holder.as_ptr() as *mut p14_array_member_copied_elementwise_WithArray);
    p14_array_member_copied_elementwise_WithArray::constructor_3(__return, RvalueRef::bind(holder));
    return;
}
pub unsafe fn test_6() {
    object!(
        source,
        (p14_array_member_copied_elementwise_WithArray),
        |source| {
            {
                p14_array_member_copied_elementwise_S::constructor_1(
                    &raw mut (*&raw mut (*source).items)[0],
                    1,
                );
                p14_array_member_copied_elementwise_S::constructor_1(
                    &raw mut (*&raw mut (*source).items)[1],
                    2,
                );
            };
        }
    );
    object!(
        copy,
        p14_array_member_copied_elementwise_WithArray::constructor_2(LvalueRef::bind(&source))
    );
    assert!(((copy.items[(0) as usize].value) == (101)));
    assert!(((copy.items[(1) as usize].value) == (102)));
    assert!(((source.items[(0) as usize].value) == (1)));
    object!(
        grid_source,
        (p14_array_member_copied_elementwise_WithGrid),
        |grid_source| {
            {
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[0])[0],
                        3,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[0])[1],
                        4,
                    );
                };
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[1])[0],
                        5,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[1])[1],
                        6,
                    );
                };
            };
        }
    );
    object!(
        grid_copy,
        p14_array_member_copied_elementwise_WithGrid::constructor_2(LvalueRef::bind(&grid_source))
    );
    assert!(((grid_copy.grid[(0) as usize][(1) as usize].value) == (104)));
    assert!(((grid_copy.grid[(1) as usize][(0) as usize].value) == (105)));
    {
        temporary!(__tmp_8: p14_array_member_copied_elementwise_WithArray = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_8,
                p14_array_member_copied_elementwise_WithArray::constructor_2(
                    &raw mut __tmp_8,
                    LvalueRef::bind(&source)
                )
            ))
            .items[(1) as usize]
                .value)
                == (102))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_4)) == (8)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_3();
    test_6();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_4);
}
