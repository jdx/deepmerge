use deepmerge_derive::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(unknown_policy = "some_value"))]
struct UnknownPolicy {
    data: String,
}

fn main() {}
