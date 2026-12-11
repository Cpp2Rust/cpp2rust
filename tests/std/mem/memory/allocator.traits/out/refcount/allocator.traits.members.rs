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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Cpp17Allocator)]
#[value_type(i32)]
#[is_always_equal]
#[byte_size(1)]
pub struct p8_max_size_default_Alloc_int_ {}
impl p8_max_size_default_Alloc_int_ {
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<i32> {
        return {
            temporary!(__tmp_0: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
            .as_pointer()
        };
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<i32>, mut n: usize) {
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
            ((Rc::new(RefCell::new(CxxAllocator::zero_init()))).as_pointer()).bind_lvalue(),
            Pointer::bind((p).clone()),
            n,
        );
    }
}
pub fn test_0() {
    let a: Value<p8_max_size_default_Alloc_int_> =
        Rc::new(RefCell::new(<p8_max_size_default_Alloc_int_>::default()));
    let mut n: <p8_max_size_default_Alloc_int_ as AllocatorTraits>::SizeType =
        <p8_max_size_default_Alloc_int_>::max_size((a.as_pointer()).bind_lvalue_const());
    assert!(
        (n == ((<u64>::MAX as u64).wrapping_div((::std::mem::size_of::<i32>() as u64))
            as <p8_max_size_default_Alloc_int_ as AllocatorTraits>::SizeType))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[byte_size(4)]
pub struct p9_select_on_container_copy_construction_default_Alloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl p9_select_on_container_copy_construction_default_Alloc_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<i32> {
        return {
            temporary!(__tmp_1: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
            .as_pointer()
        };
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<i32>, mut n: usize) {
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
            ((Rc::new(RefCell::new(CxxAllocator::zero_init()))).as_pointer()).bind_lvalue(),
            Pointer::bind((p).clone()),
            n,
        );
    }
}
impl Default for p9_select_on_container_copy_construction_default_Alloc_int_ {
    fn default() -> Self {
        { p9_select_on_container_copy_construction_default_Alloc_int_ { id: 0 } }
    }
}
pub fn test_1() {
    object!(
        a,
        p9_select_on_container_copy_construction_default_Alloc_int_::constructor_2(7)
    );
    object!(
        b,
        (p9_select_on_container_copy_construction_default_Alloc_int_),
        |b| {
            <p9_select_on_container_copy_construction_default_Alloc_int_ >::select_on_container_copy_construction((b.clone()), (a .as_pointer() ).bind_lvalue_const())
        }
    );
    assert!(({ (*b.borrow()).id } == 7));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
