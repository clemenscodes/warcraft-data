use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct FunctionKey {
    content: keybind_core_key::function::FunctionKey,
}

impl Layer for FunctionKey {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_key::function::FunctionKey> for FunctionKey {
    fn from(content: keybind_core_key::function::FunctionKey) -> Self {
        Self { content }
    }
}

impl From<FunctionKey> for keybind_core_key::function::FunctionKey {
    fn from(function_key: FunctionKey) -> Self {
        function_key.content
    }
}
