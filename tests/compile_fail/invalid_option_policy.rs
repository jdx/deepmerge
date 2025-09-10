use deepmerge::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(option = "invalid_option_policy"))]
struct BadOptionPolicy {
    value: Option<String>,
}

fn main() {}