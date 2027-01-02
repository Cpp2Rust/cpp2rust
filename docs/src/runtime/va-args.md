# Variadic Functions

Safe Rust has no `...` parameters and no `va_list`. A variadic C function is
translated as a function whose last parameter is a boxed slice of `VaArg`, an
enum with one variant per kind of value that C's default argument promotions can
produce, plus one for structs and unions:

```rust
pub enum VaArg {
    Int(i32),
    UInt(u32),
    Long(i64),
    ULong(u64),
    Double(f64),
    RawPtr(*mut c_void),
    Ptr(AnyPtr),
    Record(Rc<dyn Any>),
}
```

At a call site every extra argument is converted with `.into()`, which performs
the promotions (`char` and `short` to `int`, `float` to `double`) and erases the
type of pointers, to `AnyPtr` in the refcount model and to `*mut c_void` in the
unsafe model. Function pointers are erased in the same way. Structs and unions
derive `VaArg`, which implements their conversions to and from `VaArg::Record`.

Inside the function, a `va_list` is a pointer to the next argument: `Ptr<VaArg>`
in the refcount model and `*const VaArg` in the unsafe model. The `VaArgs`
trait, implemented for both, reads the argument and advances the pointer:

| C                 | Refcount model            | Unsafe model           |
| ----------------- | ------------------------- | ---------------------- |
| `va_list ap`      | `Ptr::<VaArg>::default()` | `::std::ptr::null()`   |
| `va_start(ap, n)` | `ap = __args.decay()`     | `ap = __args.as_ptr()` |
| `va_arg(ap, T)`   | `ap.arg::<T>()`           | `ap.arg::<T>()`        |
| `va_copy(aq, ap)` | `aq = ap.clone()`         | `aq = ap.clone()`      |
| `va_end(ap)`      | nothing                   | nothing                |

As it is a pointer like any other, a `va_list` can be passed to functions,
stored in structs, and have its address taken.

```c
int sum(int count, ...) {
  va_list ap;
  va_start(ap, count);
  int total = 0;
  for (int i = 0; i < count; i++)
    total += va_arg(ap, int);
  va_end(ap);
  return total;
}

sum(3, 10, 20, 30);
```

The refcount model produces (the loop is simplified):

```rust
pub fn sum_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut total: i32 = 0;
    // ...
    total += (*ap.borrow_mut()).arg::<i32>();
    // ...
    return total;
}

sum_0(3, Box::new([(10).into(), (20).into(), (30).into()]));
```

and the unsafe model:

```rust
pub unsafe fn sum_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut total: i32 = 0;
    // ...
    total += ap.arg::<i32>();
    // ...
    return total;
}
```

The arguments are in a `Value` in the refcount model, so that there can be
pointers to them. They are freed when the function returns, after which using a
`va_list` that points to them panics, as it would any dangling pointer.

`arg::<T>()` goes through the `VaArgGet` trait, implemented for the integer and
floating types, raw pointers, `Ptr<T>`, `AnyPtr`, `FnPtr<T>`, and the types that
derive `VaArg`. Integer variants convert freely among the integer types, as
`va_arg` does with types of the same rank; asking for a pointer where an integer
was passed, or the reverse, panics, and so does asking for a struct of another
type. Reading past the last argument panics in the refcount model, and is
undefined behavior in the unsafe model, as it is in C.

Variadic libc functions such as `printf` and `fcntl` are handled by
[variadic rules](../rules/writing-rules.md#variadic-functions). In the refcount
model, their bodies receive the same `Box<[VaArg]>`; `format_c` in the
[format module](./io.md#formatting) takes a slice of them to evaluate a format
string. The unsafe model calls most of these functions in libc directly, with
the original arguments.
