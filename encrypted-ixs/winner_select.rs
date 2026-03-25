use arcis_imports::*;

#[encrypted]
mod circuits {
    use arcis_imports::*;

    pub struct InputValues {
        a: u64,
        b: u64,
    }

    #[instruction]
    pub fn max_u64(input_ctxt: Enc<Shared, InputValues>) -> Enc<Shared, u64> {
        let input = input_ctxt.to_arcis();
        let result = if input.a > input.b { input.a } else { input.b };
        input_ctxt.owner.from_arcis(result)
    }
}