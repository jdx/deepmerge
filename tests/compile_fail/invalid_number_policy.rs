use deepmerge::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(number = "invalid_number_policy"))]
struct BadNumberPolicy {
    count: i32,
}

fn main() {}