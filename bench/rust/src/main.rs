#[path = "../../src/times.rs"]
mod times;

type Small = smallvec::SmallVec<[u32; 8]>;

fn main() {
    times::all();
}
