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
static void test_reference_casts() {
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

  // C-style, functional, and nested casts.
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

  // Single evaluation of side effects and discarded cast subscript.
  side_count = 0;
  reinterpret_cast<uint32_t &>(counted_ref(a)) += 1;
  assert(side_count == 1 && a == 13);
  ++reinterpret_cast<uint32_t &>(counted_ref(a));
  assert(side_count == 2 && a == 14);

  (void)reinterpret_cast<uint32_t (&)[2]>(counted_arr(arr))[1];
  assert(side_count == 3);
}

struct WithMatrix {
  int32_t m[2][2];
};
static int32_t matrix[2][2] = {{1, 2}, {3, 4}};
static uint32_t sum_matrix(const uint32_t (&m)[2][2]) {
  return m[0][0] + m[0][1] + m[1][0] + m[1][1];
}
static uint32_t matrix_at(int32_t (&m)[2][2], int i, int j) {
  return reinterpret_cast<uint32_t (&)[2][2]>(m)[i][j];
}

static void test_arrays_of_arrays() {
  int32_t m[2][2] = {{1, 2}, {3, 4}};
  uint32_t (&u)[2][2] = reinterpret_cast<uint32_t (&)[2][2]>(m);
  u[1][0] = 9;
  u[0][1] += 5;
  ++u[1][1];
  assert(m[1][0] == 9 && m[0][1] == 7 && m[1][1] == 5);
  assert(sum_matrix(u) == 22 &&
         sum_matrix(reinterpret_cast<uint32_t (&)[2][2]>(m)) == 22);
  assert(matrix_at(m, 1, 1) == 5);
  for (auto &row : u) {
    for (uint32_t &e : row) {
      e = e + 1;
    }
  }
  assert(m[0][0] == 2 && m[1][1] == 6);
  uint32_t *flat = reinterpret_cast<uint32_t *>(m[1]);
  assert(flat[0] == 10);
  WithMatrix s = {{{1, 2}, {3, 4}}};
  reinterpret_cast<uint32_t (&)[2][2]>(s.m)[1][0] = 7;
  assert(s.m[1][0] == 7);
  assert(reinterpret_cast<uint32_t (&)[4]>(s.m)[2] == 7);
  assert(reinterpret_cast<uint32_t &>(s.m[1]) == 7);
  reinterpret_cast<uint32_t (&)[2][2]>(matrix)[1][1] = 8;
  assert(matrix[1][1] == 8);
  int32_t line[4] = {1, 2, 3, 4};
  uint16_t (&w)[4][2] = reinterpret_cast<uint16_t (&)[4][2]>(line);
  assert(w[2][0] == 3 && w[2][1] == 0);
  w[2][1] = 1;
  assert(line[2] == 0x10003);
  int32_t (&same)[2][2] = reinterpret_cast<int32_t (&)[2][2]>(line);
  same[1][1] = 40;
  assert(line[3] == 40);
  assert(reinterpret_cast<uint32_t &>(m) == 2);
  reinterpret_cast<uint32_t &>(m) = 3;
  assert(m[0][0] == 3);
}

static int add_one(int x) { return x + 1; }

static void test_function_references() {
  void (&g)() = reinterpret_cast<void (&)()>(add_one);
  int (&h)(int) = reinterpret_cast<int (&)(int)>(g);
  assert(h(1) == 2);
  assert(reinterpret_cast<int (&)(int)>(g)(2) == 3);
  void (*p)() = reinterpret_cast<void (*)()>(add_one);
  assert(reinterpret_cast<int (*)(int)>(p)(3) == 4);
  int (*q)(int) = &reinterpret_cast<int (&)(int)>(g);
  assert(q(4) == 5 && q == add_one);
}

static void test_parentheses_and_pointers() {
  int32_t a[2] = {1, 2};
  uint32_t (&r)[2] = (reinterpret_cast<uint32_t (&)[2]>((a)));
  assert((r)[1] == 2);
  assert(((reinterpret_cast<uint32_t (&)[2]>(a)))[1] == 2);
  assert((reinterpret_cast<uint32_t *>(a))[1] == 2);
  uint32_t (*whole)[2] = &reinterpret_cast<uint32_t (&)[2]>(a);
  (*whole)[1] = 12;
  assert(a[1] == 12);
  static const uint8_t (&lit)[4] =
      reinterpret_cast<const uint8_t (&)[4]>("abc");
  assert(lit[2] == 'c');
}

int main() {
  uint32_t value = 0x04030201;
  uint8_t *bytes = reinterpret_cast<uint8_t *>(&value);
  assert(bytes[0] == 0x01);
  assert(bytes[1] == 0x02);
  assert(bytes[2] == 0x03);
  assert(bytes[3] == 0x04);

  uint8_t arr[4] = {0x01, 0x02, 0x03, 0x04};
  uint16_t *arr16 = reinterpret_cast<uint16_t *>(arr);
  assert(arr16[0] == 0x0201);
  assert(arr16[1] == 0x0403);

  test_reference_casts();
  test_arrays_of_arrays();
  test_function_references();
  test_parentheses_and_pointers();
  return 0;
}
