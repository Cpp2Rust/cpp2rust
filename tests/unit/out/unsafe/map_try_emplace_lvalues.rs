#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut made_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut visits_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_2(m: LvalueRef<Map<i32, (i32, Item)>>) -> LvalueRef<Map<i32, (i32, Item)>> {
    let m = (m.as_ptr() as *mut Map<i32, (i32, Item)>);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
    return LvalueRef::bind(m);
}
pub unsafe fn place_3(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = (n.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
    return LvalueRef::bind(n);
}
pub static mut temporary_calls_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Nested {
    pub inner: Temporary,
}
impl Nested {
    pub unsafe fn constructor_1(this: *mut Self) {
        Temporary::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_temporary_5() -> Temporary {
    return {
        let mut __v: Temporary = ZeroInitialization::zero_init();
        Temporary::constructor_1(&raw mut __v);
        __v
    };
}
pub unsafe fn make_nested_6() -> Nested {
    return {
        let mut __v: Nested = ZeroInitialization::zero_init();
        Nested::constructor_1(&raw mut __v);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub ptr: Option<Box<Temporary>>,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write({
            let mut __value = Box::new(<Temporary>::zero_init());
            <Temporary as ConstructibleFrom<_, Instantiations>>::construct_from(
                &raw mut *__value,
                (),
            );
            Some(__value)
        });
    }
    pub unsafe fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *mut Owner);
        return LvalueRef::bind(
            &(*((*this).ptr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const Temporary as *mut Temporary
                }))
            .n,
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        (&raw mut (*this).ptr).write(((*_a0).ptr).take());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Noncopy {
    pub n: i32,
}
impl Noncopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        unsafe { Noncopy { n: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Held {
    pub ptr: *const i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, n: LvalueRef<Const<i32>>) {
        let n = (n.as_ptr() as *const i32);
        (&raw mut (*this).ptr).write((n));
    }
    pub unsafe fn constructor_3(this: *mut Self, n: *const [i32; 2], mut _a1: i32) {
        (&raw mut (*this).ptr).write((*n).as_ptr());
    }
}
impl Default for Held {
    fn default() -> Self {
        unsafe {
            Held {
                ptr: std::ptr::null(),
            }
        }
    }
}
pub static mut global_values_7: std::cell::LazyCell<Map<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Map<i32, (i32, i32)> = Map::new();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7),
                ))
            });
            __static
        }
    });
pub static mut global_key_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_14: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_0: Temporary = ZeroInitialization::zero_init());
            {
                let __args = (<RvalueRef<i32>>::bind(
                    &mut (*(temporary!(__tmp_0 = make_temporary_5()))).n,
                ),);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_8)),
                    || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    },
                )
            }
        }
    });
pub static mut global_conditional_15: std::cell::LazyCell<(
    BidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let __args = (<LvalueRef<i32>>::bind(
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_13)) {
                (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)).prefix_inc())
                    as *mut i32)
            } else {
                (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)).prefix_inc())
                    as *mut i32)
            },
        ),);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_9)),
            || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(__args),
        )
    }
});
pub static mut global_owned_16: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_1: Option<Box<Temporary>> = ZeroInitialization::zero_init());
            {
                let __args = (<LvalueRef<i32>>::bind(
                    &mut (*(*temporary!(
                        __tmp_1 = {
                            let mut __value = Box::new(<Temporary>::zero_init());
                            <Temporary as ConstructibleFrom<_, Instantiations>>::construct_from(
                                &raw mut *__value,
                                (),
                            );
                            Some(__value)
                        }
                    ))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                    .n,
                ),);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_10)),
                    || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    },
                )
            }
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_14)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_14)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (5)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (5)))
    );
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_15)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_15)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)) == (1)))
    );
    let mut m: Map<i32, (i32, Item)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut counter),
                <RvalueRef<i32>>::bind(temporary!(__tmp_2 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) = 0;
    let mut hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*(*((place_3(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32))
                        .prefix_inc()),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 2)),
            );
            (*((receiver_2(LvalueRef::bind(&mut m))).as_ptr() as *mut Map<i32, (i32, Item)>))
                .try_emplace((key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                        __args,
                    )
                })
        }
    };
    assert!(
        (((((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (2)))
            && (!((hit).1)))
    );
    key.prefix_inc();
    let mut inserted: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut (*counter.prefix_inc())),
                <RvalueRef<i32>>::bind(temporary!(__tmp_4 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && ((inserted).1))
    );
    let mut assigned: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 9 }, (&mut counter as *mut i32)) {
                    (__tmp_6, __tmp_5) => {
                        __tmp_5.write(__tmp_6);
                        __tmp_5
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_7 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (!((assigned).1)))
    );
    key.prefix_inc();
    let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 4 }, (&mut counter as *mut i32)) {
                    (__tmp_9, __tmp_8) => {
                        __tmp_8.write((*__tmp_8) + __tmp_9);
                        __tmp_8
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_10 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)))
            && ((compound).1))
    );
    assert!(
        ((((*Indirection::indirection((&mut (inserted).0).bind_lvalue_const()).as_ptr())
            .1
            .value)
            == (7))
            && (((*Indirection::indirection((&mut (compound).0).bind_lvalue_const()).as_ptr())
                .1
                .value)
                == (15)))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut (*array[(index.postfix_inc()) as usize].prefix_inc())),
                <RvalueRef<i32>>::bind(temporary!(__tmp_11 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    match (
                        { 5 },
                        (&mut array[(index.postfix_inc()) as usize] as *mut i32),
                    ) {
                        (__tmp_13, __tmp_12) => {
                            __tmp_12.write(__tmp_13);
                            __tmp_12
                        }
                    },
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_14 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
                    (__tmp_16, __tmp_15) => {
                        __tmp_15.write(__tmp_16);
                        __tmp_15
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_17 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_18 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_19 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        ((((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*({
                        counter.postfix_inc();
                        &mut counter
                    })),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_20 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, Instantiations, _>(
                    __args,
                )
            })
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut unsigned_map: Map<i32, (i32, u32)> = Map::new();
    let _dtor_unsigned_map = std::mem::DropGuard::new(&raw mut unsigned_map, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut n: u32 = !0_u32;
    let mut wrapped: (BidirectionalIterator<(i32, u32)>, bool) = {
        let __args = (<LvalueRef<u32>>::bind(
            match ({ 1_u32 }, (&mut n as *mut u32)) {
                (__tmp_22, __tmp_21) => {
                    __tmp_21.write((*__tmp_21).wrapping_add(__tmp_22));
                    __tmp_21
                }
            },
        ),);
        (unsigned_map).try_emplace((key), || {
            map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, Instantiations, _>(__args)
        })
    };
    assert!(
        (((n) == (0_u32))
            && (((*Indirection::indirection((&mut (wrapped).0).bind_lvalue_const()).as_ptr()).1)
                == (0_u32)))
    );
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    let mut narrowed: (BidirectionalIterator<(i32, u32)>, bool) = {
        let __args = (<LvalueRef<u8>>::bind(
            match (
                { 2 },
                (&mut bytes[(index.postfix_inc()) as usize] as *mut u8),
            ) {
                (__tmp_24, __tmp_23) => {
                    __tmp_23.write((((*__tmp_23) as i32) + __tmp_24) as u8);
                    __tmp_23
                }
            },
        ),);
        (unsigned_map).try_emplace((key), || {
            map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, Instantiations, _>(__args)
        })
    };
    assert!(
        ((((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
            && (((*Indirection::indirection((&mut (narrowed).0).bind_lvalue_const()).as_ptr()).1)
                == (1_u32)))
    );
    let mut changed: Map<i32, (i32, i32)> = Map::new();
    let _dtor_changed = std::mem::DropGuard::new(&raw mut changed, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(changed).subscript(&(key), || 0_i32)) = 10;
    let mut effects: i32 = 0;
    let mut erased: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = (<LvalueRef<i32>>::bind(
            &mut (*({
                (changed).erase_key(&(key));
                {
                    let __tmp_25 = &mut effects;
                    (*__tmp_25).prefix_inc();
                    __tmp_25
                }
            })),
        ),);
        (changed).try_emplace((key), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(__args)
        })
    };
    assert!(
        ((((effects) == (1)) && ((erased).1))
            && (((*Indirection::indirection((&mut (erased).0).bind_lvalue_const()).as_ptr()).1)
                == (1)))
    );
    let mut updated: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = (<LvalueRef<i32>>::bind(
            &mut (*({
                (*(changed).subscript(&(key), || 0_i32)).prefix_inc();
                {
                    let __tmp_26 = &mut effects;
                    (*__tmp_26).prefix_inc();
                    __tmp_26
                }
            })),
        ),);
        (changed).try_emplace((key), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(__args)
        })
    };
    assert!(
        ((((effects) == (2)) && (!((updated).1)))
            && (((*Indirection::indirection((&mut (updated).0).bind_lvalue_const()).as_ptr()).1)
                == (2)))
    );
    let mut pointers: Map<i32, (i32, *mut i32)> = Map::new();
    let _dtor_pointers = std::mem::DropGuard::new(&raw mut pointers, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut p: *mut i32 = array.as_mut_ptr();
    let mut pointer: (BidirectionalIterator<(i32, *mut i32)>, bool) = {
        let __args = (<LvalueRef<*mut i32>>::bind(
            match ({ 1 }, (&mut p as *mut *mut i32)) {
                (__tmp_28, __tmp_27) => {
                    __tmp_27.write((*__tmp_27).offset((__tmp_28 as isize)));
                    __tmp_27
                }
            },
        ),);
        (pointers).try_emplace((key), || {
            map_emplace_constructed::<*mut i32, CxxAllocator<(i32, *mut i32)>, Instantiations, _>(
                __args,
            )
        })
    };
    assert!(
        (((p) == (array.as_mut_ptr().offset((1) as isize)))
            && (((*Indirection::indirection((&mut (pointer).0).bind_lvalue_const()).as_ptr()).1)
                == (p)))
    );
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = std::mem::DropGuard::new(&raw mut values, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(values).subscript(&(k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                let mut r0: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (<RvalueRef<i32>>::bind(&mut (*moved.prefix_inc())),);
                    (values).try_emplace((keys[(0) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    })
                };
                let mut r1: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (<LvalueRef<i32>>::bind(&mut (*forwarded.prefix_inc())),);
                    (values).try_emplace((keys[(1) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    })
                };
                let mut r2: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (<RvalueRef<i32>>::bind(&mut (*xvalue.prefix_inc())),);
                    (values).try_emplace((keys[(2) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    })
                };
                let mut r3: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (<LvalueRef<i32>>::bind(&mut (*lvalue.prefix_inc())),);
                    (values).try_emplace((keys[(3) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    })
                };
                let mut r4: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (<RvalueRef<i32>>::bind(
                        &mut (*(match ({ 5 }, (&mut assigned as *mut i32)) {
                            (__tmp_30, __tmp_29) => {
                                __tmp_29.write(__tmp_30);
                                __tmp_29
                            }
                        })),
                    ),);
                    (values).try_emplace((keys[(4) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    })
                };
                let mut r5: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (<RvalueRef<i32>>::bind(
                        match ({ 1 }, (&mut nested as *mut i32)) {
                            (__tmp_32, __tmp_31) => {
                                __tmp_31.write((*__tmp_31) + __tmp_32);
                                __tmp_31
                            }
                        },
                    ),);
                    (values).try_emplace((keys[(5) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, Instantiations, _>(
                            __args,
                        )
                    })
                };
                assert!(
                    (((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1)))
                );
                assert!(
                    (((((((((r0).1) as i32) == (!(hit != 0) as i32))
                        && ((((r1).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r2).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r3).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r4).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r5).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            ((*(values).subscript(&(k), || 0_i32))
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (4)) { 5 } else { 1 }
                                }))
                        );
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut selected: Map<i32, (i32, Item)> = Map::new();
                            let _dtor_selected =
                                std::mem::DropGuard::new(&raw mut selected, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                {
                                    let mut __begin4: *const i32 = keys.as_ptr();
                                    let mut __end4: *const i32 =
                                        keys.as_ptr().offset((3_i64) as isize);
                                    'loop_: for _ in Iterator::new(
                                        (&mut __begin4).bind_lvalue(),
                                        (&mut __end4).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = (*__begin4);
                                        (*(selected)
                                            .subscript(&(k), || <Item>::default_constructed()))
                                        .value = 42;
                                    }
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            let mut prefix: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*a.prefix_inc()) as *mut i32)
                                        } else {
                                            (&mut (*b.prefix_inc()) as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_33 = 2)),
                                    );
                                    (selected).try_emplace((keys[(0) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            Instantiations,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            let mut assignment: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(match ({ 5 }, (&mut c as *mut i32)) {
                                                (__tmp_35, __tmp_34) => {
                                                    __tmp_34.write(__tmp_35);
                                                    __tmp_34
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 6 }, (&mut d as *mut i32)) {
                                                (__tmp_37, __tmp_36) => {
                                                    __tmp_36.write(__tmp_37);
                                                    __tmp_36
                                                }
                                            }))
                                                as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_38 = 2)),
                                    );
                                    (selected).try_emplace((keys[(1) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            Instantiations,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(match ({ 1 }, (&mut e as *mut i32)) {
                                                (__tmp_40, __tmp_39) => {
                                                    __tmp_39.write((*__tmp_39) + __tmp_40);
                                                    __tmp_39
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 2 }, (&mut f as *mut i32)) {
                                                (__tmp_42, __tmp_41) => {
                                                    __tmp_41.write((*__tmp_41) + __tmp_42);
                                                    __tmp_41
                                                }
                                            }))
                                                as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_43 = 2)),
                                    );
                                    (selected).try_emplace((keys[(2) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            Instantiations,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            assert!(
                                (((a)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((b)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 1 } else { 3 })
                                        })))
                            );
                            assert!(
                                (((c)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 5 } else { 7 })
                                    } else {
                                        0
                                    }))
                                    && ((d)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 6 } else { 8 })
                                        })))
                            );
                            assert!(
                                (((e)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((f)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 2 } else { 4 })
                                        })))
                            );
                            assert!(
                                ((((((prefix).1) as i32) == (!(hit != 0) as i32))
                                    && ((((assignment).1) as i32) == (!(hit != 0) as i32)))
                                    && ((((compound).1) as i32) == (!(hit != 0) as i32)))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut (prefix).0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) { 42 } else { 3 }))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut (assignment).0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 7 } else { 8 }
                                    }))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut (compound).0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 3 } else { 4 }
                                    }))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = std::mem::DropGuard::new(&raw mut values, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((3_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(values).subscript(&(k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut member: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_44: Temporary = ZeroInitialization::zero_init());
                    {
                        let __args = (<RvalueRef<i32>>::bind(
                            &mut (*(temporary!(__tmp_44 = make_temporary_5()))).n,
                        ),);
                        (values).try_emplace((keys[(0) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_45: Nested = ZeroInitialization::zero_init());
                    {
                        let __args = (<RvalueRef<i32>>::bind(
                            &mut (*(temporary!(__tmp_45 = make_nested_6()))).inner.n,
                        ),);
                        (values).try_emplace((keys[(1) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_46: Temporary = ZeroInitialization::zero_init());
                    {
                        let __args = (<RvalueRef<i32>>::bind(
                            &mut (*(temporary!(__tmp_46 = make_temporary_5()))).data
                                [(index.postfix_inc()) as usize],
                        ),);
                        (values).try_emplace((keys[(2) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    ((((((member).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32)))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                );
                assert!(
                    (((((*Indirection::indirection((&mut (member).0).bind_lvalue_const())
                        .as_ptr())
                    .1) == (if (hit != 0) { 42 } else { 5 }))
                        && (((*Indirection::indirection((&mut (nested).0).bind_lvalue_const())
                            .as_ptr())
                        .1) == (if (hit != 0) { 42 } else { 5 })))
                        && (((*Indirection::indirection((&mut (element).0).bind_lvalue_const())
                            .as_ptr())
                        .1) == (if (hit != 0) { 42 } else { 6 })))
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references =
                                std::mem::DropGuard::new(&raw mut references, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                    (references).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            Instantiations,
                                            _,
                                        >(__args)
                                    })
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_47: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<RvalueRef<i32>>::bind(
                                            &mut (*if (choose != 0) {
                                                (&mut make_nested_6().inner.n as *mut i32)
                                            } else {
                                                (&mut (*(temporary!(__tmp_47 = make_temporary_5())))
                                                    .data
                                                    [(index.postfix_inc()) as usize]
                                                    as *mut i32)
                                            }),
                                        ),);
                                        (references).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                Instantiations,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(references)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut arrays: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_arrays =
                                std::mem::DropGuard::new(&raw mut arrays, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
                                    {
                                        let __args = (
                                            &ordinary_array,
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_48 = 0)),
                                        );
                                        (arrays).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                Instantiations,
                                                _,
                                            >(__args)
                                        })
                                    }
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            {
                                temporary!(__tmp_49: Temporary = ZeroInitialization::zero_init());
                                temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (
                                            &mut (*if (choose != 0) {
                                                (&mut make_nested_6().inner.data as *mut [i32; 2])
                                            } else {
                                                (&mut (*temporary!(__tmp_49 = make_temporary_5()))
                                                    .data
                                                    as *mut [i32; 2])
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_50 = 0)),
                                        );
                                        (arrays).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                Instantiations,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(arrays)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .ptr
                                    .offset((1) as isize))
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = std::mem::DropGuard::new(&raw mut values, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(values).subscript(&(k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut arrow: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_51: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args = (<LvalueRef<i32 >>::bind(& mut ( * ((*temporary!(__tmp_51 = {let mut __value = Box::new(<Temporary >::zero_init()); <Temporary  as ConstructibleFrom<_, Instantiations>>::construct_from(&raw mut *__value, ()); Some(__value)} ) ) ).as_deref().map_or(::std::ptr::null_mut(), |v| v as *const Temporary  as *mut Temporary ) ) . n ),);
                        (values).try_emplace((keys[(0) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_52: Option<Box<Nested>> = ZeroInitialization::zero_init());
                    {
                        let __args = (<LvalueRef<i32 >>::bind(& mut ( * ((*temporary!(__tmp_52 = {let mut __value = Box::new(<Nested >::zero_init()); <Nested  as ConstructibleFrom<_, Instantiations>>::construct_from(&raw mut *__value, ()); Some(__value)} ) ) ).as_deref().map_or(::std::ptr::null_mut(), |v| v as *const Nested  as *mut Nested ) ) . inner . n ),);
                        (values).try_emplace((keys[(1) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_53: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args = (<LvalueRef<i32 >>::bind(& mut ( * ((*temporary!(__tmp_53 = {let mut __value = Box::new(<Temporary >::zero_init()); <Temporary  as ConstructibleFrom<_, Instantiations>>::construct_from(&raw mut *__value, ()); Some(__value)} ) ) ).as_deref().map_or(::std::ptr::null_mut(), |v| v as *const Temporary  as *mut Temporary ) ) . data [ ( index .postfix_inc() ) as usize ] ),);
                        (values).try_emplace((keys[(2) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut get: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_54: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args = (<LvalueRef<i32 >>::bind(& mut ( * (( * (temporary!(__tmp_54 = {let mut __value = Box::new(<Temporary >::zero_init()); <Temporary  as ConstructibleFrom<_, Instantiations>>::construct_from(&raw mut *__value, ()); Some(__value)} ) ) ) ).as_deref_mut().map_or(::std::ptr::null_mut(), |v| v as *mut Temporary ) ) . n ),);
                        (values).try_emplace((keys[(3) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut deref: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_55: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args = (<LvalueRef<i32 >>::bind(& mut ( ( * ((*temporary!(__tmp_55 = {let mut __value = Box::new(<Temporary >::zero_init()); <Temporary  as ConstructibleFrom<_, Instantiations>>::construct_from(&raw mut *__value, ()); Some(__value)} ) ) ).as_deref().map_or(::std::ptr::null_mut(), |v| v as *const Temporary  as *mut Temporary ) ) ) . n ),);
                        (values).try_emplace((keys[(4) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                let mut indirect: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_57: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    temporary!(__tmp_56: Option<Box<Option<Box<Temporary>>>> = ZeroInitialization::zero_init());
                    {
                        let __args = (<LvalueRef<i32>>::bind(
                            &mut (*(*(*temporary!(
                                __tmp_56 = {
                                    let mut __value =
                                        Box::new(<Option<Box<Temporary>>>::zero_init());
                                    <Option<Box<Temporary>> as ConstructibleFrom<
                                        _,
                                        Instantiations,
                                    >>::construct_from(
                                        &raw mut *__value,
                                        (<RvalueRef<Option<Box<Temporary>>>>::bind(temporary!(
                                            __tmp_57 = {
                                                let mut __value =
                                                    Box::new(<Temporary>::zero_init());
                                                <Temporary as ConstructibleFrom<
                                                    _,
                                                    Instantiations,
                                                >>::construct_from(
                                                    &raw mut *__value, ()
                                                );
                                                Some(__value)
                                            }
                                        )),),
                                    );
                                    Some(__value)
                                }
                            ))
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Option<Box<Temporary>> as *mut Option<Box<Temporary>>
                            }))
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Temporary as *mut Temporary
                            }))
                            .n,
                        ),);
                        (values).try_emplace((keys[(5) as usize]), || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(i32, i32)>,
                                Instantiations,
                                _,
                            >(__args)
                        })
                    }
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((((((arrow).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32)))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                        && ((((get).1) as i32) == (!(hit != 0) as i32)))
                        && ((((deref).1) as i32) == (!(hit != 0) as i32)))
                        && ((((indirect).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            ((*(values).subscript(&(k), || 0_i32))
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (2)) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references =
                                std::mem::DropGuard::new(&raw mut references, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                    (references).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            Instantiations,
                                            _,
                                        >(__args)
                                    })
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_58: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                temporary!(__tmp_59: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(*temporary!(
                                                __tmp_58 = {
                                                    let mut __value =
                                                        Box::new(<Temporary>::zero_init());
                                                    <Temporary as ConstructibleFrom<
                                                        _,
                                                        Instantiations,
                                                    >>::construct_from(
                                                        &raw mut *__value, ()
                                                    );
                                                    Some(__value)
                                                }
                                            ))
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |v| {
                                                v as *const Temporary as *mut Temporary
                                            }))
                                            .n
                                                as *mut i32)
                                        } else {
                                            (&mut (*(*temporary!(
                                                __tmp_59 = {
                                                    let mut __value =
                                                        Box::new(<Temporary>::zero_init());
                                                    <Temporary as ConstructibleFrom<
                                                        _,
                                                        Instantiations,
                                                    >>::construct_from(
                                                        &raw mut *__value, ()
                                                    );
                                                    Some(__value)
                                                }
                                            ))
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |v| {
                                                v as *const Temporary as *mut Temporary
                                            }))
                                            .data
                                                [(index.postfix_inc()) as usize]
                                                as *mut i32)
                                        }),);
                                        (references).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                Instantiations,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(references)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut owners: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_owners =
                                std::mem::DropGuard::new(&raw mut owners, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            {
                                temporary!(__tmp_60: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<LvalueRef<Const<i32>>>::bind(
                                            ((Owner::value(LvalueRef::bind(
                                                &mut (*(temporary!(
                                                    __tmp_60,
                                                    Owner::constructor_1(&raw mut __tmp_60)
                                                ))),
                                            )))
                                            .as_ptr()
                                                as *const i32),
                                        ),);
                                        (owners).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                Instantiations,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(owners)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    let mut move_only: Map<i32, (i32, (Option<Box<Noncopy>>, i32))> = Map::new();
    let _dtor_move_only = std::mem::DropGuard::new(&raw mut move_only, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut move_new: (
        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        temporary!(__tmp_61: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <RvalueRef<Option<Box<Noncopy>>>>::bind(temporary!(
                    __tmp_61 = {
                        let mut __value = Box::new(<Noncopy>::zero_init());
                        <Noncopy as ConstructibleFrom<_, Instantiations>>::construct_from(
                            &raw mut *__value,
                            (),
                        );
                        Some(__value)
                    }
                )),
                <RvalueRef<i32>>::bind(temporary!(__tmp_62 = 7)),
            );
            (move_only).try_emplace((key), || {
                map_emplace_constructed::<
                    (Option<Box<Noncopy>>, i32),
                    CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
                    Instantiations,
                    _,
                >(__args)
            })
        }
    };
    let mut move_hit: (
        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        temporary!(__tmp_63: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <RvalueRef<Option<Box<Noncopy>>>>::bind(temporary!(
                    __tmp_63 = {
                        let mut __value = Box::new(<Noncopy>::zero_init());
                        <Noncopy as ConstructibleFrom<_, Instantiations>>::construct_from(
                            &raw mut *__value,
                            (),
                        );
                        Some(__value)
                    }
                )),
                <RvalueRef<i32>>::bind(temporary!(__tmp_64 = 9)),
            );
            (move_only).try_emplace((key), || {
                map_emplace_constructed::<
                    (Option<Box<Noncopy>>, i32),
                    CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
                    Instantiations,
                    _,
                >(__args)
            })
        }
    };
    assert!((((move_new).1) && (!((move_hit).1))));
    assert!(
        ((((*(((*Indirection::indirection((&mut (move_new).0).bind_lvalue_const()).as_ptr())
            .1)
            .0)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Noncopy
                as *mut Noncopy))
        .n) == (5))
            && ((((*Indirection::indirection((&mut (move_hit).0).bind_lvalue_const()).as_ptr())
                .1)
                .1)
                == (7)))
    );
    let mut strings: Map<i32, (i32, Vec<libc::c_char>)> = Map::new();
    let _dtor_strings = std::mem::DropGuard::new(&raw mut strings, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"value".as_ptr()),
        (0..)
            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = std::mem::DropGuard::new(&raw mut text, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let __args = (&std::mem::transmute(*b"original\0"),);
        (strings).try_emplace((key), || {
            map_emplace_constructed::<
                Vec<libc::c_char>,
                CxxAllocator<(i32, Vec<libc::c_char>)>,
                Instantiations,
                _,
            >(__args)
        })
    };
    let mut string_hit: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = {
        let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
            &mut (*({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
                &mut text
            })),
        ),);
        (strings).try_emplace((key), || {
            map_emplace_constructed::<
                Vec<libc::c_char>,
                CxxAllocator<(i32, Vec<libc::c_char>)>,
                Instantiations,
                _,
            >(__args)
        })
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (3))
            && (!((string_hit).1)))
            && ((text) == {
                std::slice::from_raw_parts(
                    (c"value".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    key.prefix_inc();
    let mut string_new: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = {
        let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
            &mut (*({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
                &mut text
            })),
        ),);
        (strings).try_emplace((key), || {
            map_emplace_constructed::<
                Vec<libc::c_char>,
                CxxAllocator<(i32, Vec<libc::c_char>)>,
                Instantiations,
                _,
            >(__args)
        })
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (4)) && ((string_new).1))
            && (((*Indirection::indirection((&mut (string_new).0).bind_lvalue_const()).as_ptr())
                .1)
                == {
                    std::slice::from_raw_parts(
                        (c"value".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
    );
    return 0;
}
pub struct Instantiations;
impl ConstructibleFrom<(), Instantiations> for Temporary {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Temporary::constructor_1(__p);
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, i32)>, (RvalueRef<i32>,), Instantiations>
    for i32
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut i32,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, i32)>, (LvalueRef<i32>,), Instantiations>
    for i32
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut i32,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        Instantiations,
    > for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_2(__p, LvalueRef::bind(args_2), (*args_3));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, u32)>, (LvalueRef<u32>,), Instantiations>
    for u32
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, u32)>>,
        p: *mut u32,
        __args: (LvalueRef<u32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, u32)>);
        let args = (args.as_ptr() as *mut u32);
        &({
            let __p: *mut u32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, u32)>, (LvalueRef<u8>,), Instantiations> for u32 {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, u32)>>,
        p: *mut u32,
        __args: (LvalueRef<u8>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, u32)>);
        let args = (args.as_ptr() as *mut u8);
        &({
            let __p: *mut u32 = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args) as u32));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<(i32, *mut i32)>, (LvalueRef<*mut i32>,), Instantiations>
    for *mut i32
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, *mut i32)>>,
        p: *mut *mut i32,
        __args: (LvalueRef<*mut i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, *mut i32)>);
        let args = (args.as_ptr() as *mut *mut i32);
        &({
            let __p: *mut *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<i32>,), Instantiations>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (RvalueRef<i32>,), Instantiations>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (*const [i32; 2], RvalueRef<i32>),
        Instantiations,
    > for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (*const [i32; 2], RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_3(__p, args_2, (*args_3));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (*mut [i32; 2], RvalueRef<i32>),
        Instantiations,
    > for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (*mut [i32; 2], RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_3(__p, args_2, (*args_3));
            __p
        });
    }
}
impl ConstructibleFrom<(), Instantiations> for Nested {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Nested::constructor_1(__p);
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Option<Box<Temporary>>>,), Instantiations>
    for Option<Box<Temporary>>
{
    unsafe fn construct_from(
        p: *mut Option<Box<Temporary>>,
        __args: (RvalueRef<Option<Box<Temporary>>>,),
    ) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Option<Box<Temporary>>);
        &({
            let __p: *mut Option<Box<Temporary>> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).take());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<Const<i32>>,), Instantiations>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *const i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
        (RvalueRef<Option<Box<Noncopy>>>, RvalueRef<i32>),
        Instantiations,
    > for (Option<Box<Noncopy>>, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>>,
        p: *mut (Option<Box<Noncopy>>, i32),
        __args: (RvalueRef<Option<Box<Noncopy>>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>);
        let args_2 = (args_2.as_ptr() as *mut Option<Box<Noncopy>>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (Option<Box<Noncopy>>, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write(((cpp_move!(args_2)), (cpp_move!(args_3))));
            __p
        });
    }
}
impl ConstructibleFrom<(), Instantiations> for Noncopy {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write(<Self>::default());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Vec<libc::c_char>)>,
        (*const [libc::c_char; 9],),
        Instantiations,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
        p: *mut Vec<libc::c_char>,
        __args: (*const [libc::c_char; 9],),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write({
                let mut __tmp_65 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_65),
                    (0..).take_while(|&i| *(__tmp_65).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Vec<libc::c_char>)>,
        (RvalueRef<Vec<libc::c_char>>,),
        Instantiations,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        });
    }
}
impl Constructor<()> for Item {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_0);
    std::cell::LazyCell::force(&*&raw const visits_1);
    std::cell::LazyCell::force(&*&raw const temporary_calls_4);
    std::cell::LazyCell::force(&*&raw const global_values_7);
    std::cell::LazyCell::force(&*&raw const global_key_8);
    std::cell::LazyCell::force(&*&raw const conditional_key_9);
    std::cell::LazyCell::force(&*&raw const owned_key_10);
    std::cell::LazyCell::force(&*&raw const global_a_11);
    std::cell::LazyCell::force(&*&raw const global_b_12);
    std::cell::LazyCell::force(&*&raw const global_choose_13);
    std::cell::LazyCell::force(&*&raw const global_temporary_14);
    std::cell::LazyCell::force(&*&raw const global_conditional_15);
    std::cell::LazyCell::force(&*&raw const global_owned_16);
}
