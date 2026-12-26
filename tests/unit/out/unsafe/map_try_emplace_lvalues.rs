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
        (&raw mut (*this).ptr).write(Some(new_object::<Temporary, _, _>(())));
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
            let __args = make_temporary_5().n;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_8)),
                || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
            )
        }
    });
pub static mut global_conditional_15: std::cell::LazyCell<(
    BidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let __args = if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_13)) {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)).prefix_inc())
        } else {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)).prefix_inc())
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_9)),
            || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
        )
    }
});
pub static mut global_owned_16: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_0: Option<Box<Temporary>> = ZeroInitialization::zero_init());
            {
                let __args = (*(*temporary!(__tmp_0 = Some(new_object::<Temporary, _, _>(()))))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                .n;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_10)),
                    || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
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
        ((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut global_temporary_14
        )) as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_temporary_14
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (5)))
    );
    assert!(
        ((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16))
            as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_owned_16
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (5)))
    );
    assert!(
        ((((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut global_conditional_15
        )) as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_conditional_15
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)) == (1)))
    );
    let mut m: Map<i32, (i32, Item)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut counter),
                <RvalueRef<i32>>::bind(temporary!(__tmp_1 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) = 0;
    let mut hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*(*((place_3(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32))
                        .prefix_inc()),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_2 = 2)),
            );
            (*((receiver_2(LvalueRef::bind(&mut m))).as_ptr() as *mut Map<i32, (i32, Item)>))
                .try_emplace((key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
                })
        }
    };
    assert!(
        (((((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (2)))
            && (!(*(((&raw const (*(&mut hit
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    key.prefix_inc();
    let mut inserted: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut (*counter.prefix_inc())),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (*(((&raw const (*(&mut inserted
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
    );
    let mut assigned: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 9 }, (&mut counter as *mut i32)) {
                    (__tmp_5, __tmp_4) => {
                        __tmp_4.write(__tmp_5);
                        __tmp_4
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_6 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (!(*(((&raw const (*(&mut assigned
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    key.prefix_inc();
    let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 4 }, (&mut counter as *mut i32)) {
                    (__tmp_8, __tmp_7) => {
                        __tmp_7.write((*__tmp_7) + __tmp_8);
                        __tmp_7
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_9 = 2)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)))
            && (*(((&raw const (*(&mut compound
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
    );
    assert!(
        ((((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut inserted
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, Item)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Item))
            .value)
            == (7))
            && (((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut compound
                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, Item)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Item))
                .value)
                == (15)))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut (*array[(index.postfix_inc()) as usize].prefix_inc())),
                <RvalueRef<i32>>::bind(temporary!(__tmp_10 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    match (
                        { 5 },
                        (&mut array[(index.postfix_inc()) as usize] as *mut i32),
                    ) {
                        (__tmp_12, __tmp_11) => {
                            __tmp_11.write(__tmp_12);
                            __tmp_11
                        }
                    },
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_13 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
                    (__tmp_15, __tmp_14) => {
                        __tmp_14.write(__tmp_15);
                        __tmp_14
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_16 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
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
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_17 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    choose = true;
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
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        ((((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*({
                        counter.postfix_inc();
                        &mut counter
                    })),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_19 = 3)),
            );
            (m).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut unsigned_map: Map<i32, (i32, u32)> = Map::new();
    let _dtor_unsigned_map = DestroyGuard::new(&raw mut unsigned_map);
    let mut n: u32 = !0_u32;
    let mut wrapped: (BidirectionalIterator<(i32, u32)>, bool) = {
        let __args = {
            n = (n).wrapping_add(1_u32);
            n
        };
        (unsigned_map).try_emplace((key), || {
            map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, _, _>(__args)
        })
    };
    assert!(
        (((n) == (0_u32))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut wrapped
                    as *const (BidirectionalIterator<(i32, u32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, u32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, u32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut u32))
                == (0_u32)))
    );
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    let mut narrowed: (BidirectionalIterator<(i32, u32)>, bool) = {
        let __args = (match ({ 2 }, &mut (bytes[(index.postfix_inc()) as usize])) {
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = (((*__tmp_21) as i32) + __tmp_20) as u8;
                (*__tmp_21)
            }
        } as u32);
        (unsigned_map).try_emplace((key), || {
            map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, _, _>(__args)
        })
    };
    assert!(
        ((((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut narrowed
                    as *const (BidirectionalIterator<(i32, u32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, u32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, u32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut u32))
                == (1_u32)))
    );
    let mut changed: Map<i32, (i32, i32)> = Map::new();
    let _dtor_changed = DestroyGuard::new(&raw mut changed);
    (*(((changed).subscript(&(key), || 0_i32)).as_ptr() as *mut i32)) = 10;
    let mut effects: i32 = 0;
    let mut erased: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = {
            (changed).erase_key(&(key));
            (*effects.prefix_inc())
        };
        (changed).try_emplace((key), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
        })
    };
    assert!(
        ((((effects) == (1))
            && (*(((&raw const (*(&mut erased
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut erased
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (1)))
    );
    let mut updated: (BidirectionalIterator<(i32, i32)>, bool) = {
        let __args = {
            (*(((changed).subscript(&(key), || 0_i32)).as_ptr() as *mut i32)).prefix_inc();
            (*effects.prefix_inc())
        };
        (changed).try_emplace((key), || {
            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
        })
    };
    assert!(
        ((((effects) == (2))
            && (!(*(((&raw const (*(&mut updated
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut updated
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (2)))
    );
    let mut pointers: Map<i32, (i32, *mut i32)> = Map::new();
    let _dtor_pointers = DestroyGuard::new(&raw mut pointers);
    let mut p: *mut i32 = array.as_mut_ptr();
    let mut pointer: (BidirectionalIterator<(i32, *mut i32)>, bool) = {
        let __args = {
            p = (p).wrapping_add((1 as i32) as usize);
            p
        };
        (pointers).try_emplace((key), || {
            map_emplace_constructed::<*mut i32, CxxAllocator<(i32, *mut i32)>, _, _>(__args)
        })
    };
    assert!(
        (((p) == (array.as_mut_ptr().offset((1) as isize)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut pointer
                    as *const (BidirectionalIterator<(i32, *mut i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut BidirectionalIterator<(i32, *mut i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, *mut i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut *mut i32))
                == (p)))
    );
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = DestroyGuard::new(&raw mut values);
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
                            (*(((values).subscript(&(k), || 0_i32)).as_ptr() as *mut i32)) = 42;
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
                    let __args = (*moved.prefix_inc());
                    (values).try_emplace((keys[(0) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r1: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*forwarded.prefix_inc());
                    (values).try_emplace((keys[(1) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r2: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*xvalue.prefix_inc());
                    (values).try_emplace((keys[(2) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r3: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = (*lvalue.prefix_inc());
                    (values).try_emplace((keys[(3) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r4: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = {
                        assigned = 5;
                        assigned
                    };
                    (values).try_emplace((keys[(4) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut r5: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = {
                        nested += 1;
                        nested
                    };
                    (values).try_emplace((keys[(5) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                assert!(
                    (((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1)))
                );
                assert!(
                    ((((((((*(((&raw const (*(&mut r0
                        as *const (BidirectionalIterator<(i32, i32)>, bool)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut r1
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r2
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r3
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r4
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r5
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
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
                            (((values).subscript(&(k), || 0_i32).read())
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
                            let _dtor_selected = DestroyGuard::new(&raw mut selected);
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
                                        (*(((selected)
                                            .subscript(&(k), || <Item>::default_constructed()))
                                        .as_ptr()
                                            as *mut Item))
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
                                temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*a.prefix_inc()) as *mut i32)
                                        } else {
                                            (&mut (*b.prefix_inc()) as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_22 = 2)),
                                    );
                                    (selected).try_emplace((keys[(0) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            let mut assignment: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(match ({ 5 }, (&mut c as *mut i32)) {
                                                (__tmp_24, __tmp_23) => {
                                                    __tmp_23.write(__tmp_24);
                                                    __tmp_23
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 6 }, (&mut d as *mut i32)) {
                                                (__tmp_26, __tmp_25) => {
                                                    __tmp_25.write(__tmp_26);
                                                    __tmp_25
                                                }
                                            }))
                                                as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_27 = 2)),
                                    );
                                    (selected).try_emplace((keys[(1) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                }
                            };
                            let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(match ({ 1 }, (&mut e as *mut i32)) {
                                                (__tmp_29, __tmp_28) => {
                                                    __tmp_28.write((*__tmp_28) + __tmp_29);
                                                    __tmp_28
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 2 }, (&mut f as *mut i32)) {
                                                (__tmp_31, __tmp_30) => {
                                                    __tmp_30.write((*__tmp_30) + __tmp_31);
                                                    __tmp_30
                                                }
                                            }))
                                                as *mut i32)
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_32 = 2)),
                                    );
                                    (selected).try_emplace((keys[(2) as usize]), || {
                                        map_emplace_constructed::<
                                            Item,
                                            CxxAllocator<(i32, Item)>,
                                            _,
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
                                (((((*(((&raw const (*(&mut prefix
                                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut bool))
                                    as i32)
                                    == (!(hit != 0) as i32))
                                    && (((*(((&raw const (*(&mut assignment
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut bool))
                                        as i32)
                                        == (!(hit != 0) as i32)))
                                    && (((*(((&raw const (*(&mut compound
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut bool))
                                        as i32)
                                        == (!(hit != 0) as i32)))
                            );
                            assert!(
                                (((*(((&raw const (*(Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut prefix
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, Item)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                                    as *const (i32, Item)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut Item))
                                    .value)
                                    == (if (hit != 0) { 42 } else { 3 }))
                            );
                            assert!(
                                (((*(((&raw const (*(Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut assignment
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, Item)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                                    as *const (i32, Item)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut Item))
                                    .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 7 } else { 8 }
                                    }))
                            );
                            assert!(
                                (((*(((&raw const (*(Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut compound
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, Item)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                                    as *const (i32, Item)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut Item))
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
                let _dtor_values = DestroyGuard::new(&raw mut values);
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
                            (*(((values).subscript(&(k), || 0_i32)).as_ptr() as *mut i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut member: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = make_temporary_5().n;
                    (values).try_emplace((keys[(0) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = make_nested_6().inner.n;
                    (values).try_emplace((keys[(1) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    let __args = make_temporary_5().data[(index.postfix_inc()) as usize];
                    (values).try_emplace((keys[(2) as usize]), || {
                        map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                    })
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((*(((&raw const (*(&mut member
                        as *const (BidirectionalIterator<(i32, i32)>, bool)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut nested
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut element
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                assert!(
                    ((((*(((&raw const (*(Indirection::indirection(
                        (&mut (*(((&raw const (*(&mut member
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .0)
                            .bind_lvalue_const())
                        .as_ptr()
                            as *mut BidirectionalIterator<(i32, i32)>)))
                            .bind_lvalue_const()
                    )
                    .as_ptr() as *const (i32, i32)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut i32))
                        == (if (hit != 0) { 42 } else { 5 }))
                        && ((*(((&raw const (*(Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut nested
                                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                                .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                            as *const (i32, i32)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut i32))
                            == (if (hit != 0) { 42 } else { 5 })))
                        && ((*(((&raw const (*(Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut element
                                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                                .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                            as *const (i32, i32)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut i32))
                            == (if (hit != 0) { 42 } else { 6 })))
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references = DestroyGuard::new(&raw mut references);
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                    (references).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            _,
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
                                temporary!(__tmp_33: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<RvalueRef<i32>>::bind(
                                            &mut (*if (choose != 0) {
                                                (&mut make_nested_6().inner.n as *mut i32)
                                            } else {
                                                (&mut (*(temporary!(__tmp_33 = make_temporary_5())))
                                                    .data
                                                    [(index.postfix_inc()) as usize]
                                                    as *mut i32)
                                            }),
                                        ),);
                                        (references).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(((references)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .as_ptr()
                                        as *mut Held))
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
                            let _dtor_arrays = DestroyGuard::new(&raw mut arrays);
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    let __args = {
                                        let mut __v: Held = ZeroInitialization::zero_init();
                                        Held::constructor_3(&raw mut __v, &ordinary_array, 0);
                                        __v
                                    };
                                    (arrays).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            _,
                                            _,
                                        >(__args)
                                    })
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            {
                                temporary!(__tmp_34: Temporary = ZeroInitialization::zero_init());
                                temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (
                                            (if (choose != 0) {
                                                (&mut make_nested_6().inner.data as *mut [i32; 2])
                                            } else {
                                                (&mut (*temporary!(__tmp_34 = make_temporary_5()))
                                                    .data
                                                    as *mut [i32; 2])
                                            }
                                                as *mut [i32; 2]),
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_35 = 0)),
                                        );
                                        (arrays).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(((arrays)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .as_ptr()
                                        as *mut Held))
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
                let _dtor_values = DestroyGuard::new(&raw mut values);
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
                            (*(((values).subscript(&(k), || 0_i32)).as_ptr() as *mut i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut arrow: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_36: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*(*temporary!(__tmp_36 = Some(new_object::<Temporary, _, _>(()))))
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |v| {
                                    v as *const Temporary as *mut Temporary
                                }))
                            .n;
                        (values).try_emplace((keys[(0) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_37: Option<Box<Nested>> = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*(*temporary!(__tmp_37 = Some(new_object::<Nested, _, _>(()))))
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |v| {
                                    v as *const Nested as *mut Nested
                                }))
                            .inner
                            .n;
                        (values).try_emplace((keys[(1) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_38: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*(*temporary!(__tmp_38 = Some(new_object::<Temporary, _, _>(()))))
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |v| {
                                    v as *const Temporary as *mut Temporary
                                }))
                            .data[(index.postfix_inc()) as usize];
                        (values).try_emplace((keys[(2) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut get: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_39: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*(*(temporary!(__tmp_39 = Some(new_object::<Temporary, _, _>(())))))
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |v| v as *mut Temporary))
                            .n;
                        (values).try_emplace((keys[(3) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut deref: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_40: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args =
                            (*(((*temporary!(__tmp_40 = Some(new_object::<Temporary, _, _>(()))))
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |v| {
                                    v as *const Temporary as *mut Temporary
                                })
                                .bind_lvalue())
                            .as_ptr() as *mut Temporary))
                                .n;
                        (values).try_emplace((keys[(4) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                let mut indirect: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_42: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    temporary!(__tmp_41: Option<Box<Option<Box<Temporary>>>> = ZeroInitialization::zero_init());
                    {
                        let __args = (*(((*(((*temporary!(
                            __tmp_41 =
                                Some(new_object::<Option<Box<Temporary>>, _, _>((<RvalueRef<
                                    Option<Box<Temporary>>,
                                >>::bind(
                                    temporary!(
                                    __tmp_42 = Some(new_object::<Temporary, _, _>(()))
                                )
                                ),)))
                        ))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Option<Box<Temporary>> as *mut Option<Box<Temporary>>
                        })
                        .bind_lvalue())
                        .as_ptr()
                            as *mut Option<Box<Temporary>>))
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Temporary as *mut Temporary
                            })
                            .bind_lvalue())
                        .as_ptr() as *mut Temporary))
                            .n;
                        (values).try_emplace((keys[(5) as usize]), || {
                            map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
                        })
                    }
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    ((((((((*(((&raw const (*(&mut arrow
                        as *const (BidirectionalIterator<(i32, i32)>, bool)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut nested
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut element
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut get
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut deref
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut indirect
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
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
                            (((values).subscript(&(k), || 0_i32).read())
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
                            let _dtor_references = DestroyGuard::new(&raw mut references);
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                    (references).try_emplace((key), || {
                                        map_emplace_constructed::<
                                            Held,
                                            CxxAllocator<(i32, Held)>,
                                            _,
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
                                temporary!(__tmp_43: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                temporary!(__tmp_44: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<LvalueRef<i32>>::bind(if (choose != 0) {
                                            (&mut (*(*temporary!(
                                                __tmp_43 = Some(new_object::<Temporary, _, _>(()))
                                            ))
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |v| {
                                                v as *const Temporary as *mut Temporary
                                            }))
                                            .n
                                                as *mut i32)
                                        } else {
                                            (&mut (*(*temporary!(
                                                __tmp_44 = Some(new_object::<Temporary, _, _>(()))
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
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(((references)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .as_ptr()
                                        as *mut Held))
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
                            let _dtor_owners = DestroyGuard::new(&raw mut owners);
                            {
                                temporary!(__tmp_45: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let __args = (<LvalueRef<Const<i32>>>::bind(
                                            ((Owner::value(LvalueRef::bind(
                                                &mut (*(temporary!(
                                                    __tmp_45,
                                                    Owner::constructor_1(&raw mut __tmp_45)
                                                ))),
                                            )))
                                            .as_ptr()
                                                as *const i32),
                                        ),);
                                        (owners).try_emplace((key), || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(i32, Held)>,
                                                _,
                                                _,
                                            >(__args)
                                        })
                                    };
                                    value = (*(*(((owners)
                                        .subscript(&(key), || <Held>::default_constructed()))
                                    .as_ptr()
                                        as *mut Held))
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
    let _dtor_move_only = DestroyGuard::new(&raw mut move_only);
    let mut move_new: (
        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        temporary!(__tmp_46: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <RvalueRef<Option<Box<Noncopy>>>>::bind(temporary!(
                    __tmp_46 = Some(new_object::<Noncopy, _, _>(()))
                )),
                <RvalueRef<i32>>::bind(temporary!(__tmp_47 = 7)),
            );
            (move_only).try_emplace((key), || {
                map_emplace_constructed::<
                    (Option<Box<Noncopy>>, i32),
                    CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
                    _,
                    _,
                >(__args)
            })
        }
    };
    let mut move_hit: (
        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        temporary!(__tmp_48: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <RvalueRef<Option<Box<Noncopy>>>>::bind(temporary!(
                    __tmp_48 = Some(new_object::<Noncopy, _, _>(()))
                )),
                <RvalueRef<i32>>::bind(temporary!(__tmp_49 = 9)),
            );
            (move_only).try_emplace((key), || {
                map_emplace_constructed::<
                    (Option<Box<Noncopy>>, i32),
                    CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
                    _,
                    _,
                >(__args)
            })
        }
    };
    assert!(
        ((*(((&raw const (*(&mut move_new
            as *const (
                BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                bool
            )))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && (!(*(((&raw const (*(&mut move_hit
                as *const (
                    BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                    bool
                )))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    assert!(
        ((((*(*(((&raw const (*(&mut (*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut move_new
                as *const (
                    BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                    bool
                )))
                .0)
                .bind_lvalue_const())
            .as_ptr()
                as *mut BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>)))
                .bind_lvalue_const()
        )
        .as_ptr()
            as *const (i32, (Option<Box<Noncopy>>, i32))))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut (Option<Box<Noncopy>>, i32)))
            as *const (Option<Box<Noncopy>>, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<Noncopy>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Noncopy
                as *mut Noncopy))
        .n) == (5))
            && ((*(((&raw const (*(&mut (*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut move_hit
                    as *const (
                        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                        bool
                    )))
                    .0)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>)))
                    .bind_lvalue_const()
            )
            .as_ptr()
                as *const (i32, (Option<Box<Noncopy>>, i32))))
                .1)
                .bind_lvalue_const())
            .as_ptr()
                as *mut (Option<Box<Noncopy>>, i32)))
                as *const (Option<Box<Noncopy>>, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (7)))
    );
    let mut strings: Map<i32, (i32, Vec<libc::c_char>)> = Map::new();
    let _dtor_strings = DestroyGuard::new(&raw mut strings);
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"value".as_ptr()),
        (0..)
            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        let __args =
            ((c"original".as_ptr().cast::<[libc::c_char; 9]>() as *const [libc::c_char; 9]),);
        (strings ).try_emplace((key ), || map_emplace_constructed::<Vec<libc::c_char> , CxxAllocator<(i32, Vec<libc::c_char>)> , _, _>(__args))
    };
    let mut string_hit: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = {
        let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
            &mut (*({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
                &mut text
            })),
        ),);
        (strings ).try_emplace((key ), || map_emplace_constructed::<Vec<libc::c_char> , CxxAllocator<(i32, Vec<libc::c_char>)> , _, _>(__args))
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (3))
            && (!(*(((&raw const (*(&mut string_hit
                as *const (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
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
        (strings ).try_emplace((key ), || map_emplace_constructed::<Vec<libc::c_char> , CxxAllocator<(i32, Vec<libc::c_char>)> , _, _>(__args))
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (4))
            && (*(((&raw const (*(&mut string_new
                as *const (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut string_new
                    as *const (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut BidirectionalIterator<(i32, Vec<libc::c_char>)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, Vec<libc::c_char>)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Vec<libc::c_char>))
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
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for Temporary {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Temporary::constructor_1(__p);
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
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
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<i32>,), OrphanRuleMarker>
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
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (RvalueRef<i32>,), OrphanRuleMarker>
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
        (*mut [i32; 2], RvalueRef<i32>),
        OrphanRuleMarker,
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
impl ConstructibleFrom<(), OrphanRuleMarker> for Nested {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Nested::constructor_1(__p);
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Option<Box<Temporary>>>,), OrphanRuleMarker>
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
impl
    Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<Const<i32>>,), OrphanRuleMarker>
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
        OrphanRuleMarker,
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
impl ConstructibleFrom<(), OrphanRuleMarker> for Noncopy {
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
        OrphanRuleMarker,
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
                let mut __tmp_50 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_50),
                    (0..).take_while(|&i| *(__tmp_50).add(i) != 0).count() + 1,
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
        OrphanRuleMarker,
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
