//! Minimal 3D vector helper shared by planning modules.

use serde_json::Value;

pub fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let mut out = [0.0; 3];
    for (o, c) in out.iter_mut().zip(a) {
        *o = c.as_f64().filter(|x| x.is_finite())?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_finite_vec3() {
        assert_eq!(vec3(Some(&json!([1.0, 2.5, -3.0]))), Some([1.0, 2.5, -3.0]));
        assert_eq!(vec3(Some(&json!([1.0, 2.0]))), None);
        assert_eq!(vec3(None), None);
    }
}
