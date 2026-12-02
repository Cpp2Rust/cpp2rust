// ADDITIONAL_COMPILE_FLAGS: -std=c++17

#include <array>
#include <cstdio>

int bump(int *calls, int delta) {
  *calls += delta;
  return *calls;
}

std::array<int, 1> &pick(std::array<int, 1> &a, int *calls) {
  ++*calls;
  return a;
}

int global_calls = 0;
std::array<int, 1> global_array{};
std::array<int, 1> &global_pick() {
  ++global_calls;
  return global_array;
}
auto global_size = global_pick().size();

std::array<int, 3> make_array(int *calls) {
  ++*calls;
  return {1, 2, 3};
}

const char *tag(int *calls) {
  ++*calls;
  return "";
}

__attribute__((pure)) constexpr int read_calls(int *calls) {
  return __builtin_is_constant_evaluated() ? 1 : *calls;
}

int main() {
  auto size = global_size;
  std::printf("global n=%zu calls=%d\n", size, global_calls);
  std::array<int, 1> a{};
  int calls = 0;
  auto n = pick(a, &calls).size();
  std::printf("array n=%zu calls=%d\n", n, calls);

  calls = 0;
  auto result = __builtin_expect(bump(&calls, 1), bump(&calls, 2));
  std::printf("order value=%ld calls=%d\n", result, calls);
  calls = 0;
  n = make_array(&calls).size();
  std::printf("temporary n=%zu calls=%d\n", n, calls);
  calls = 0;
  auto nan = __builtin_nanf(tag(&calls));
  std::printf("pointer nan=%d calls=%d\n", nan != nan, calls);
  calls = 2;
  result = __builtin_expect(read_calls(&calls), bump(&calls, 2));
  std::printf("snapshot value=%ld state=%d\n", result, calls);
  calls = 0;
  result = __builtin_expect(1, ++calls);
  std::printf("pure n=%zu value=%ld folded=%ld calls=%d\n", a.size(),
              __builtin_expect(10, 1), result, calls);
}
