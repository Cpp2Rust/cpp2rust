#include <cstdio>
#include <memory>

unsigned rows[2][2] = {{0, 10}, {20, 30}};
unsigned global = 10;
unsigned mutate_global() {
  global = 20;
  return 5;
}
struct Holder {
  unsigned value;
} holder{10};
unsigned inspect(unsigned value) { return value + holder.value; }

unsigned selections;
struct Temp {
  std::unique_ptr<unsigned> value = std::make_unique<unsigned>(10);
  unsigned &get() {
    ++selections;
    return *value;
  }
  unsigned *data() {
    ++selections;
    return value.get();
  }
};
int read(unsigned &value) { return value; }

template <class T> void test() {
  T a[] = {10, 20, 30, 40};
  int i = 0;
  a[i++] += 5;
  T compound = (a[i++] += 5);
  T assigned = (a[i++] = 99);
  T local = 10;
  T scalar = (local += 5);
  T element = (a[0] += 5);
  std::printf("%d %d %d %d\n", (int)local, (int)scalar, (int)element,
              (int)a[0]);
  std::printf("%d %d %d: %d %d %d %d\n", i, (int)compound, (int)assigned,
              (int)a[0], (int)a[1], (int)a[2], (int)a[3]);
}

int main() {
  test<unsigned>();
  test<short>();
  Temp{}.get() += 5;
  unsigned temporary = (Temp{}.data()[0] += 5);
  int read_result = read(Temp{}.get() = 99);
  std::printf("%d %u %u\n", read_result, temporary, selections);
  int row = 0;
  unsigned nested = (rows[rows[row++][0]][0] += 1);
  unsigned global_result = (global += mutate_global());
  std::printf("%u %u\n", global_result, global);
  std::printf("%u\n", inspect(holder.value += mutate_global()));
  std::printf("%d %u %u\n", row, nested, rows[0][0]);
  struct Slot {
    unsigned &value;
  };
  unsigned index = 0, other = 77;
  Slot slots[] = {{index}, {other}};
  unsigned member = (slots[index].value += 1);
  std::printf("%u %u %u\n", index, other, member);
  index = 0;
  member = (slots[index].value = 1);
  std::printf("%u %u %u\n", index, other, member);
  struct Index {
    unsigned value;
  } first{0}, second{77};
  struct Group {
    Index &ref;
  } groups[] = {{first}, {second}};
  member = (groups[first.value].ref.value += 1);
  std::printf("%u %u %u\n", first.value, second.value, member);
  int values[2] = {1, 2};
  int *p = values + 1;
  int j = 0;
  int *q = (*(&p + j++) -= 1);
  std::printf("%d %d %d\n", j, p == values, q == values);
  unsigned x = 10;
  unsigned *alias = &x;
  auto mutate = [alias]() {
    *alias = 20;
    return 5u;
  };
  x += mutate();
  std::printf("%u\n", x);
  unsigned captured = 10;
  auto change = [&captured]() {
    captured = 20;
    return 5u;
  };
  captured += change();
  std::printf("%u\n", captured);
  short outer = 10;
  short *ptr = &outer;
  auto update = [&]() { return (outer += (*ptr = -1, 0.5)); };
  int updated = update();
  std::printf("%d %d\n", updated, (int)outer);
  bool flags[] = {false};
  int i = 0;
  bool result = (flags[i++] += 0.5);
  std::printf("%d %d %d\n", i, (int)result, (int)flags[0]);
  unsigned a[2] = {10, 20};
  unsigned (&ref)[2] = a;
  i = 0;
  unsigned v = ((++i, ref)[0] += 5);
  std::printf("%d %u %u %u\n", i, v, a[0], a[1]);
  unsigned *target = &v;
  unsigned comma = ((++i, *target) += 1);
  std::printf("%d %u %u\n", i, comma, *target);
}
