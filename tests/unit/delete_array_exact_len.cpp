#include <cassert>
#include <cstdio>
#include <deque>
#include <memory>
#include <utility>
#include <vector>

int g_byte_dtors = 0;
int g_byte_sum = 0;

struct Byte {
  unsigned char v;
  Byte() : v(7) {}
  ~Byte() {
    ++g_byte_dtors;
    g_byte_sum += v;
  }
};

int g_next_id = 1;
int g_log[32];
int g_log_len = 0;

struct Small {
  int id;
  Small() : id(g_next_id++) {}
  ~Small() { g_log[g_log_len++] = id; }
};

int g_empty_ctors = 0;
int g_empty_dtors = 0;

struct Empty {
  Empty() { ++g_empty_ctors; }
  ~Empty() { ++g_empty_dtors; }
};

struct WithVec {
  std::vector<int> items;
  WithVec() { items.push_back(42); }
  int first() const { return items[0]; }
};

static bool check_and_delete(int *p) {
  bool ok = p != nullptr;
  delete[] p;
  return ok;
}

static std::unique_ptr<int[]> &get_u_after_delete(std::unique_ptr<int[]> &u,
                                                  int *raw) {
  delete[] raw;
  return u;
}

static int size_from_delete(int *p) {
  int n = p[0];
  delete[] p;
  return n;
}

int main() {
  // Small non-bucket-aligned arrays must destroy only the allocated elements.
  Byte *b1 = new Byte[1];
  delete[] b1;
  assert(g_byte_dtors == 1);
  assert(g_byte_sum == 7);

  Byte *b3 = new Byte[3];
  delete[] b3;
  assert(g_byte_dtors == 4);
  assert(g_byte_sum == 28);

  // Zero-length arrays must return non-null distinct pointers and delete
  // safely.
  int *z1 = new int[0];
  int *z2 = new int[0];
  assert(z1 != nullptr && z2 != nullptr && z1 != z2);
  delete[] z1;
  delete[] z2;

  Small *zs = new Small[0];
  assert(zs != nullptr);
  delete[] zs;
  assert(g_next_id == 1 && g_log_len == 0);

  // Deleting a null pointer is a no-op.
  Small *np = nullptr;
  delete[] np;
  assert(g_log_len == 0);

  // Reverse destruction order and exact element count for 4-byte structs.
  Small *s1 = new Small[1];
  delete[] s1;
  Small *s3 = new Small[3];
  delete[] s3;
  assert(g_log_len == 4);
  assert(g_log[0] == 1 && g_log[1] == 4 && g_log[2] == 3 && g_log[3] == 2);

  // Empty structs (zero-sized in Rust) must destroy the exact count.
  Empty *e0 = new Empty[0];
  delete[] e0;
  assert(g_empty_ctors == 0 && g_empty_dtors == 0);
  Empty *e4 = new Empty[4];
  delete[] e4;
  assert(g_empty_ctors == 4 && g_empty_dtors == 4);

  // Const-pointer array delete and 2D array with destructor.
  const Small *cs = new Small[2];
  delete[] cs;
  assert(g_log_len == 6 && g_log[4] == 6 && g_log[5] == 5);

  Small(*a2d)[2] = new Small[2][2];
  delete[] a2d;
  assert(g_log_len == 10 && g_log[6] == 10 && g_log[7] == 9 && g_log[8] == 8 &&
         g_log[9] == 7);

  // Struct with a Rust Drop field (Vec) via delete[].
  WithVec *wv = new WithVec[2];
  assert(wv[0].first() == 42 && wv[1].first() == 42);
  delete[] wv;

  // Assignment, temporary delete[], and zero-length/runtime initializer lists.
  int *ap = nullptr;
  ap = new int[3];
  ap[2] = 9;
  assert(ap[2] == 9);
  delete[] ap;
  delete[] (new Small[1]);
  assert(g_log_len == 11 && g_log[10] == 11);

  int *ci = new int[4]{10, 20};
  assert(ci[0] == 10 && ci[1] == 20 && ci[2] == 0 && ci[3] == 0);
  delete[] ci;

  // std::unique_ptr<T[]> with direct, conditional, cast, binary-conditional,
  // statement-expression, and init-list array-new expressions.
  bool cond = true;
  std::unique_ptr<int[]> u1(cond ? new int[2] : new int[3]);
  u1[1] = 17;
  assert(u1[1] == 17);
  u1.reset(!cond ? new int[2] : new int[3]);
  u1[2] = 29;
  assert(u1[2] == 29);

  std::unique_ptr<int[]> u2 = std::unique_ptr<int[]>(
      check_and_delete(new int[1]) ? new int[2] : new int[3]);
  u2[0] = 31;
  assert(u2[0] == 31);

  std::unique_ptr<int[]> u3(static_cast<int *>(new int[2]));
  u3[1] = 41;
  assert(u3[1] == 41);

  std::unique_ptr<int[]> u4((int *)new int[2]);
  u4[0] = 53;
  assert(u4[0] == 53);

  std::unique_ptr<int[]> u5(new int[2]{11, 22});
  assert(u5[0] == 11 && u5[1] == 22);

  std::unique_ptr<const int[]> u6(const_cast<const int *>(new int[2]{3, 4}));
  assert(u6[0] == 3 && u6[1] == 4);
  u6.reset(const_cast<const int *>(new int[2]{7, 8}));
  assert(u6[0] == 7 && u6[1] == 8);

  std::unique_ptr<int[]> u7(const_cast<int *>(new const int[2]{5, 6}));
  assert(u7[0] == 5 && u7[1] == 6);

  using IntPtr = int *;
  std::unique_ptr<int[]> u8(IntPtr(new int[3]));
  u8[2] = 61;
  assert(u8[2] == 61);
  u8.reset(IntPtr(new int[2]{62, 63}));
  assert(u8[0] == 62 && u8[1] == 63);

  std::unique_ptr<int[]> u9(new int[2] ?: new int[3]);
  u9[1] = 71;
  assert(u9[1] == 71);
  u9.reset(new int[2] ?: new int[3]);
  u9[1] = 72;
  assert(u9[1] == 72);

  std::unique_ptr<int[]> u10(({
    int *tmp = new int[1];
    tmp[0] = 3;
    int n = tmp[0];
    delete[] tmp;
    new int[n];
  }));
  u10[2] = 81;
  assert(u10[2] == 81);
  u10.reset(({
    int n = 4;
    new int[n];
  }));
  u10[3] = 82;
  assert(u10[3] == 82);

  get_u_after_delete(u10, new int[1]).reset(new int[3]{91, 92, 93});
  assert(u10[0] == 91 && u10[2] == 93);

  std::unique_ptr<int[]> u11(new int[size_from_delete(new int[1]{3})]);
  u11[2] = 99;
  assert(u11[2] == 99);

  // Forwarding paths into std::unique_ptr<T[]> construction and reset.
  std::vector<std::unique_ptr<int[]>> vec_u;
  vec_u.emplace_back(new int[3]);
  vec_u[0][2] = 101;
  assert(vec_u[0][2] == 101);

  std::deque<std::unique_ptr<int[]>> deq_u;
  deq_u.emplace_back(new int[3]);
  deq_u.front()[2] = 102;
  assert(deq_u.front()[2] == 102);

  std::pair<int, std::unique_ptr<int[]>> pair_u(1, new int[3]);
  pair_u.second[2] = 103;
  assert(pair_u.second[2] == 103);

  std::unique_ptr<int[]> u12(std::move(new int[3]));
  u12[2] = 104;
  assert(u12[2] == 104);
  u12.reset(std::move(new int[3]));
  u12[2] = 105;
  assert(u12[2] == 105);

  std::unique_ptr<int[]> u13(std::forward<int *>(new int[3]));
  u13[1] = 106;
  assert(u13[1] == 106);

  std::unique_ptr<int[]> u14(cond ? std::move(new int[2]{107, 108})
                                  : std::move(new int[2]{109, 110}));
  assert(u14[0] == 107 && u14[1] == 108);

  std::unique_ptr<int[]> u15(static_cast<int *&&>(new int[2]{111, 112}));
  assert(u15[0] == 111 && u15[1] == 112);

  std::unique_ptr<int[]> u16(static_cast<int *const &>(new int[2]{113, 114}));
  assert(u16[0] == 113 && u16[1] == 114);

  std::unique_ptr<int[]> u17((int *&&)new int[2]{115, 116});
  assert(u17[0] == 115 && u17[1] == 116);

  std::unique_ptr<int[]> u18((int *){new int[3]});
  u18[2] = 117;
  assert(u18[2] == 117);

  // Nested raw array allocations inside unique_ptr<int*[]> initializers.
  std::unique_ptr<int *[]> u19(
      new int *[2]{new int[3]{1, 2, 3}, new int[2]{4, 5}});
  assert(u19[0][2] == 3 && u19[1][1] == 5);
  delete[] u19[0];
  delete[] u19[1];

  std::printf("ok\n");
  return 0;
}
