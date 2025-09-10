use deepmerge::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(string = "invalid_string_policy"))]
struct BadStringPolicy {
    text: String,
}

fn main() {}