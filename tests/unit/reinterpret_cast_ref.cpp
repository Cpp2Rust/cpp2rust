#include <cassert>
#include <cstdint>
#include <utility>

struct Pair {
  uint16_t lo;
  uint16_t hi;
  uint32_t sum() const { return lo + hi; }
};

struct WithArray {
  int32_t tag;
  int32_t arr[2];
};

static int add1(int x) { return x + 1; }

static uint32_t &as_u32(int32_t &x) { return reinterpret_cast<uint32_t &>(x); }

static uint32_t only_read() {
  int32_t x = -1;
  return reinterpret_cast<uint32_t &>(x);
}

static uint32_t take_arr_ref(uint32_t (&a)[2]) { return a[0] + a[1]; }

static uint32_t (&ret_arr_ref(int32_t (&a)[2]))[2] {
  return reinterpret_cast<uint32_t (&)[2]>(a);
}

static uint32_t subscript_ptr_casts_on_arr_ref(int32_t (&a)[2],
                                               const int32_t (&ca)[2]) {
  uint32_t u = reinterpret_cast<uint32_t *>(a)[1];
  int32_t s = static_cast<const int32_t *>(a)[1];
  int32_t c = const_cast<int32_t *>(ca)[1];
  reinterpret_cast<uint32_t *>(a)[0] = 77;
  return u + static_cast<uint32_t>(s) + static_cast<uint32_t>(c);
}

static int side_count = 0;

static int32_t &counted_ref(int32_t &x) {
  ++side_count;
  return x;
}

static int32_t (&counted_arr(int32_t (&a)[2]))[2] {
  ++side_count;
  return a;
}

using URef = uint32_t &;

// Reference-target reinterpret_cast and equivalent lvalue bitcasts.
int main() {
  // Scalar reads, writes, compound assignment, increment, and address-of.
  int32_t x = -1;
  uint32_t &u = reinterpret_cast<uint32_t &>(x);
  assert(u == 0xffffffffu);
  u = 42;
  assert(x == 42);

  reinterpret_cast<uint32_t &>(x) = 7;
  assert(x == 7 && u == 7);
  reinterpret_cast<uint32_t &>(x) += 3;
  assert(x == 10);
  ++reinterpret_cast<uint32_t &>(x);
  assert(x == 11);

  uint32_t *up = &reinterpret_cast<uint32_t &>(x);
  assert(*up == 11);

  assert(only_read() == 0xffffffffu);
  as_u32(x) = 99;
  assert(x == 99);

  // Const reference and rvalue reference targets.
  const int32_t cx = -3;
  const uint32_t &cu = reinterpret_cast<const uint32_t &>(cx);
  assert(cu == 0xfffffffdu);
  assert(reinterpret_cast<const uint32_t &>(cx) == 0xfffffffdu);

  uint32_t &&rv = reinterpret_cast<uint32_t &&>(std::move(x));
  assert(rv == 99);
  rv = 123;
  assert(x == 123);

  // Narrower byte inspection and struct reinterpretation.
  uint32_t packed = 0x12345678u;
  uint8_t &first_byte = reinterpret_cast<uint8_t &>(packed);
  assert(first_byte == 0x78);
  first_byte = 0x99;
  assert(packed == 0x12345699u);

  Pair &pr = reinterpret_cast<Pair &>(packed);
  assert(pr.lo == 0x5699 && pr.hi == 0x1234);
  assert(pr.sum() == 0x5699u + 0x1234u);
  pr.hi = 0x00ab;
  assert(packed == 0x00ab5699u);

  Pair copy = reinterpret_cast<Pair &>(packed);
  assert(copy.lo == 0x5699 && copy.hi == 0x00ab);
  assert(reinterpret_cast<Pair &>(packed).lo == 0x5699);
  reinterpret_cast<Pair &>(packed).lo = 0x00cd;
  assert(packed == 0x00ab00cdu);

  // Pointer and void* reference casts.
  int32_t a = 12, b = 34;
  int32_t *pa = &a;
  void *&vp = reinterpret_cast<void *&>(pa);
  assert(*static_cast<int32_t *>(vp) == 12);
  vp = &b;
  assert(*pa == 34);
  int32_t *&pa2 = reinterpret_cast<int32_t *&>(vp);
  assert(*pa2 == 34);

  // Array reference casts: array-to-array, scalar-to-array, and field array.
  int32_t arr[2] = {10, 20};
  uint32_t (&uarr)[2] = reinterpret_cast<uint32_t (&)[2]>(arr);
  assert(uarr[0] == 10 && uarr[1] == 20);
  uarr[1] = 30;
  assert(arr[1] == 30);
  assert(take_arr_ref(reinterpret_cast<uint32_t (&)[2]>(arr)) == 40);
  ret_arr_ref(arr)[0] = 15;
  assert(arr[0] == 15);
  reinterpret_cast<uint32_t (&)[2]>(arr)[1] = 35;
  assert(arr[1] == 35);
  uint32_t *decayed = reinterpret_cast<uint32_t (&)[2]>(arr);
  assert(decayed[0] == 15 && decayed[1] == 35);
  assert(const_cast<uint32_t (&)[2]>(
             reinterpret_cast<const uint32_t (&)[2]>(arr))[1] == 35);
  assert(subscript_ptr_casts_on_arr_ref(arr, arr) == 105 && arr[0] == 77);
  int32_t *arrp = arr;
  assert(reinterpret_cast<uint32_t *&>(arrp)[1] == 35);
  reinterpret_cast<uint32_t *&>(arrp) += 1;
  assert(*arrp == 35);
  reinterpret_cast<uint32_t *&>(arrp) -= 1;
  assert(*arrp == 77);

  uint32_t word = 0x04030201u;
  uint8_t (&bytes)[4] = reinterpret_cast<uint8_t (&)[4]>(word);
  assert(bytes[0] == 1 && bytes[1] == 2 && bytes[2] == 3 && bytes[3] == 4);
  bytes[2] = 0xaa;
  assert(word == 0x04aa0201u);
  reinterpret_cast<uint8_t (&)[4]>(word)[1] = 0xbb;
  assert(word == 0x04aabb01u);
  assert(const_cast<uint8_t (&)[4]>(
             reinterpret_cast<const uint8_t (&)[4]>(word))[1] == 0xbb);

  // String-literal array reference casts (narrow, parenthesized, and UTF-16).
  const uint8_t (&bs)[4] = reinterpret_cast<const uint8_t (&)[4]>("abc");
  assert(bs[0] == 'a' && bs[1] == 'b' && bs[2] == 'c' && bs[3] == 0);
  const uint8_t (&pbs)[4] = reinterpret_cast<const uint8_t (&)[4]>(("abc"));
  assert(pbs[0] == 'a' && pbs[3] == 0);
  assert(reinterpret_cast<const uint8_t (&)[4]>("abc")[1] == 'b');
  const uint8_t (&wbs)[4] = reinterpret_cast<const uint8_t (&)[4]>(u"a");
  assert(wbs[0] == 'a' && wbs[1] == 0 && wbs[2] == 0 && wbs[3] == 0);

  WithArray wa = {7, {100, 200}};
  uint32_t (&wa_arr)[2] = reinterpret_cast<uint32_t (&)[2]>(wa.arr);
  assert(wa_arr[0] == 100 && wa_arr[1] == 200);
  wa_arr[0] = 111;
  assert(wa.arr[0] == 111);
  uint32_t &wa0 = reinterpret_cast<uint32_t &>(wa.arr);
  wa0 = 112;
  assert(wa.arr[0] == 112);

  // C-style, functional, nested, and function-reference casts.
  uint32_t &cstyle = (uint32_t &)x;
  cstyle = 200;
  assert(x == 200);
  (uint32_t &)x = 201;
  assert(x == 201);

  const int32_t *cp = &x;
  (uint32_t &)(*cp) = 205;
  assert(x == 205);
  uint32_t &cptr_ref = (uint32_t &)(*cp);
  cptr_ref = 206;
  assert(x == 206);
  const int32_t &cr = x;
  (uint32_t &)cr = 207;
  assert(x == 207);
  uint32_t &cref_ref = (uint32_t &)cr;
  cref_ref = 208;
  assert(x == 208);

  URef func_cast = URef(x);
  func_cast = 202;
  assert(x == 202);
  (URef(x)) = 203;
  assert(x == 203);

  int32_t &roundtrip =
      reinterpret_cast<int32_t &>(reinterpret_cast<uint32_t &>(x));
  roundtrip = 204;
  assert(x == 204);

  void (&fvoid)() = reinterpret_cast<void (&)()>(add1);
  int (&fback)(int) = reinterpret_cast<int (&)(int)>(fvoid);
  assert(fback(41) == 42);
  assert(reinterpret_cast<int (&)(int)>(fvoid)(99) == 100);

  // Single evaluation of side effects and discarded cast subscript.
  side_count = 0;
  reinterpret_cast<uint32_t &>(counted_ref(a)) += 1;
  assert(side_count == 1 && a == 13);
  ++reinterpret_cast<uint32_t &>(counted_ref(a));
  assert(side_count == 2 && a == 14);

  (void)reinterpret_cast<uint32_t (&)[2]>(counted_arr(arr))[1];
  assert(side_count == 3);

  return 0;
}
