everything follows the same shape: `name: type = value`
or `name := value` where type is inferred

```
x: int = 30
name := "Aaro"
mut count := 0    # immutable unless marked mut
count += 1
```

function body is always `= expr` (block is an expression too)

```
fn add(a: int, b: int): int = a + b

fn greet(name: str) = {
  msg := "hello {name}"
  print(msg)
}

double := fn(x: int) = x * 2
```

types

```
type User(name: str, age: int)

type Shape =
  | Circle(r: float)
  | Rect(w: float, h: float)

u := User(name: "Aaro", age: 30)
u2 := User(..u, age: 31)
```

control

```
fn area(s: Shape): float = match s {
  Circle(r) => 3.14159 * r * r
  Rect(w, h) => w * h
}

label := if u.age >= 18 { "adult" } else { "minor" }

for x in 0..10 { print(x) }
for count < 5 { count += 1 }
```

thanks Zig and Rust
`T? = Some(T) | None`
`T!E = Ok(T) | Err(E)`

```
first := users[0]              # has type User?
port := env("PORT") ?? "8080"
text := read(path)?
```

generics

```
fn map[T, U](xs: [T], f: fn(T): U): [U] = {
  mut out: [U] = []
  for x in xs { out += [f(x)] }
  out
}

ages := ["Aaro": 30] # type [str: int]
names := users.filter(fn(u) = u.age > 30).map(fn(u) = u.name)
```

others

```
use fs
use json

pointers?

x.f(y) is sugar for f(x, y), no methods or classes

records ()
maps    []
blocks  {}
```
