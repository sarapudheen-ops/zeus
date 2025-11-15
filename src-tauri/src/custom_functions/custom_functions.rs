use deno_core::JsRuntime;
use deno_core::RuntimeOptions;
use std::collections::HashMap;

pub struct CustomFunctionManager {
    functions: HashMap<String, String>,
}

impl CustomFunctionManager {
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
        }
    }

    pub fn add_function(&mut self, name: String, code: String) {
        self.functions.insert(name, code);
    }

    pub fn execute_function(&self, name: &str, args: &[f64]) -> Result<f64, String> {
        let code = self.functions.get(name).ok_or("Function not found")?;
        let mut rt = JsRuntime::new(RuntimeOptions::default());
        let script = format!(
            "const args = {:?};
            {};
            {}",
            args,
            code,
            format!("{}(...args)", name)
        );
        let result = rt.execute_script("<custom>", script.into()).map_err(|e| e.to_string())?;
        let scope = &mut rt.handle_scope();
        let local = deno_core::v8::Local::new(scope, result);
        let deserialized = deno_core::serde_v8::from_v8(scope, local).map_err(|e| e.to_string())?;
        Ok(deserialized)
    }
}
