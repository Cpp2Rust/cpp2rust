extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl ConstructibleFrom<(LvalueRef<p1_template_constructor_from_own_type_Probe>,)>
    for p1_template_constructor_from_own_type_Probe
{
    fn constructor(
        this: Ptr<Self>,
        (u,): (LvalueRef<p1_template_constructor_from_own_type_Probe>,),
    ) {
        let u = u.as_pointer();
        field!(this, value).write((u.with(|__s| __s.value) + 1));
    }
}
impl ConvertibleTo<p1_template_constructor_from_own_type_Probe>
    for LvalueRef<p1_template_constructor_from_own_type_Probe>
{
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
)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_template_constructor_from_own_type_Probe {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConvertibleTo<p1_template_constructor_from_own_type_Probe> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_template_constructor_from_own_type_Probe {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_template_constructor_from_own_type_Probe as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_template_constructor_from_own_type_Probe> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_template_constructor_from_own_type_Probe {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_template_constructor_from_own_type_Probe as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_template_constructor_from_own_type_Probe> for RvalueRef<i32> {}
pub fn test_0() {
    object!(
        probe,
        p1_template_constructor_from_own_type_Probe,
        (i32,),
        (22,)
    );
    object!(
        converted,
        p1_template_constructor_from_own_type_Probe,
        (LvalueRef<p1_template_constructor_from_own_type_Probe>,),
        (LvalueRef::bind(probe.as_pointer()),)
    );
    assert!(({ (*converted.borrow()).value } == 23));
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
)]
#[byte_size(4)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_implicit_conversion_by_constructor_Meters {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConvertibleTo<p1_implicit_conversion_by_constructor_Meters> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_implicit_conversion_by_constructor_Meters {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_implicit_conversion_by_constructor_Meters as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_implicit_conversion_by_constructor_Meters> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_implicit_conversion_by_constructor_Meters {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_implicit_conversion_by_constructor_Meters as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_implicit_conversion_by_constructor_Meters> for RvalueRef<i32> {}
pub fn test_1() {
    let mut m: p1_implicit_conversion_by_constructor_Meters = {
        let __v: Value<p1_implicit_conversion_by_constructor_Meters> = Rc::new(RefCell::new(
            <p1_implicit_conversion_by_constructor_Meters>::zero_init(),
        ));
        ConvertibleTo::convert(5, __v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((m.value == 5));
    let source: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let copied: Value<(
        Value<p1_implicit_conversion_by_constructor_Meters>,
        Value<i64>,
    )> = Rc::new(RefCell::new({
        object!(
            __first,
            p1_implicit_conversion_by_constructor_Meters,
            (LvalueRef<Const<i32>>,),
            (LvalueRef::<Const<i32>>::bind(
                (*source.borrow()).0.as_pointer()
            ),)
        );
        object!(
            __second,
            i64,
            (LvalueRef<Const<i32>>,),
            (LvalueRef::<Const<i32>>::bind(
                (*source.borrow()).1.as_pointer()
            ),)
        );
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(
        ({
            ({ (*(*copied.borrow()).0.borrow()).value } == 3)
                && ((*(*copied.borrow()).1.borrow()) == 4_i64)
        })
    );
    let moved: Value<(
        Value<p1_implicit_conversion_by_constructor_Meters>,
        Value<i64>,
    )> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(6)),
            Rc::new(RefCell::new(7)),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => {
                object!(
                    __first,
                    p1_implicit_conversion_by_constructor_Meters,
                    (RvalueRef<i32>,),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer()
                    ),)
                );
                object!(
                    __second,
                    i64,
                    (RvalueRef<i32>,),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer()
                    ),)
                );
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(
        ({
            ({ (*(*moved.borrow()).0.borrow()).value } == 6)
                && ((*(*moved.borrow()).1.borrow()) == 7_i64)
        })
    );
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
)]
#[byte_size(4)]
pub struct p2_explicit_constructor_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl ConstructibleFrom<(i32,)> for p2_explicit_constructor_Celsius {
    fn constructor(this: Ptr<Self>, (mut d,): (i32,)) {
        field!(this, degrees).write(d);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p2_explicit_constructor_Celsius {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p2_explicit_constructor_Celsius as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p2_explicit_constructor_Celsius {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p2_explicit_constructor_Celsius as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
pub fn test_2() {
    object!(direct, p2_explicit_constructor_Celsius, (i32,), (3,));
    assert!(({ (*direct.borrow()).degrees } == 3));
    let mut cast: p2_explicit_constructor_Celsius = {
        let __v: Value<p2_explicit_constructor_Celsius> =
            Rc::new(RefCell::new(<p2_explicit_constructor_Celsius>::zero_init()));
        <p2_explicit_constructor_Celsius as ConstructibleFrom<(i32,)>>::constructor(
            __v.as_pointer(),
            (4,),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((cast.degrees == 4));
    let converted: Value<(Value<p2_explicit_constructor_Celsius>, Value<i32>)> =
        Rc::new(RefCell::new(
            match (Rc::new(RefCell::new((
                Rc::new(RefCell::new(5)),
                Rc::new(RefCell::new(6)),
            )))
            .as_pointer(),)
            {
                (__tmp_1,) => {
                    object!(
                        __first,
                        p2_explicit_constructor_Celsius,
                        (RvalueRef<i32>,),
                        (RvalueRef::<i32>::bind(
                            (*__tmp_1.upgrade().deref()).0.as_pointer()
                        ),)
                    );
                    object!(
                        __second,
                        i32,
                        (RvalueRef<i32>,),
                        (RvalueRef::<i32>::bind(
                            (*__tmp_1.upgrade().deref()).1.as_pointer()
                        ),)
                    );
                    (
                        Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                        Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                    )
                }
            },
        ));
    assert!(
        ({
            ({ (*(*converted.borrow()).0.borrow()).degrees } == 5)
                && ((*(*converted.borrow()).1.borrow()) == 6)
        })
    );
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
)]
#[byte_size(4)]
pub struct p2_explicit_constructor_and_conversion_function_Source {
    #[offset(0)]
    pub value: i32,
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
)]
#[byte_size(4)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    #[offset(0)]
    pub from: i32,
}
impl ConstructibleFrom<(LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,)>
    for p2_explicit_constructor_and_conversion_function_Target
{
    fn constructor(
        this: Ptr<Self>,
        (_a0,): (LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,),
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, from).write(1);
    }
}
impl ConstructibleFrom<(RvalueRef<p2_explicit_constructor_and_conversion_function_Source>,)>
    for p2_explicit_constructor_and_conversion_function_Target
{
    fn constructor(
        this: Ptr<Self>,
        (src,): (RvalueRef<p2_explicit_constructor_and_conversion_function_Source>,),
    ) {
        {
            <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFrom<(
                LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
            )>>::constructor(this, (src.into(),))
        }
    }
}
impl ConstructibleFrom<(i32,)> for p2_explicit_constructor_and_conversion_function_Target {
    fn constructor(this: Ptr<Self>, (mut f,): (i32,)) {
        field!(this, from).write(f);
    }
}
impl ConvertibleTo<p2_explicit_constructor_and_conversion_function_Target> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)>
    for p2_explicit_constructor_and_conversion_function_Target
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFrom<(i32 ,)>>::constructor(this, (copy_constructed(src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p2_explicit_constructor_and_conversion_function_Target>
    for LvalueRef<Const<i32>>
{
}
impl ConstructibleFrom<(RvalueRef<i32>,)>
    for p2_explicit_constructor_and_conversion_function_Target
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFrom<(i32 ,)>>::constructor(this, (move_constructed(&src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p2_explicit_constructor_and_conversion_function_Target> for RvalueRef<i32> {}
impl
    ConversionFunction<
        p2_explicit_constructor_and_conversion_function_Target,
        LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    > for p2_explicit_constructor_and_conversion_function_Source
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
        to: Ptr<p2_explicit_constructor_and_conversion_function_Target>,
    ) {
        let this = this.as_pointer();
        <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFrom<(i32 ,)>>::constructor(to.clone(), (2 ,)) ;
        return;
    }
}
impl
    ImplicitConversionFunction<
        p2_explicit_constructor_and_conversion_function_Target,
        LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    > for p2_explicit_constructor_and_conversion_function_Source
{
}
pub fn test_3() {
    let source: Value<p2_explicit_constructor_and_conversion_function_Source> = Rc::new(
        RefCell::new(p2_explicit_constructor_and_conversion_function_Source { value: 0 }),
    );
    object!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target,
        (LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,),
        (LvalueRef::bind(source.as_pointer()),)
    );
    assert!(({ (*direct.borrow()).from } == 1));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = {
        let __v: Value<p2_explicit_constructor_and_conversion_function_Target> = Rc::new(
            RefCell::new(<p2_explicit_constructor_and_conversion_function_Target>::default()),
        );
        p2_explicit_constructor_and_conversion_function_Source::conversion_function(
            LvalueRef::bind(source.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((copied.from == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
