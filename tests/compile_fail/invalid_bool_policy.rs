use deepmerge::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(bool = "invalid_bool_policy"))]
struct BadBoolPolicy {
    flag: bool,
}

fn main() {}