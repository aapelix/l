fn add(a: int, b: int): int = a + b
fn add2(a: int, b: int): int = {
    a + b
}

fn main(): void = {
    double := fn(x: int) = x * 2
}

# name: type = value
#
# := infers type
# name := value
