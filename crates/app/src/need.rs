#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Need {
    pub id: &'static str,
    pub text: &'static str,
}

pub fn untold(needs: &[Need], told: &str) -> Vec<Need> {
    needs.iter().filter(|n| told.split('.').all(|t| t != n.id)).copied().collect()
}

pub fn remember(told: &str, need: Need) -> String {
    if told.is_empty() { need.id.into() } else { format!("{told}.{}", need.id) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_need_is_told_only_once() {
        let needs = [Need { id: "mouse", text: "a" }, Need { id: "tray", text: "b" }];
        let mut told = String::new();
        for left in [2, 1, 0] {
            let new = untold(&needs, &told);
            assert_eq!(new.len(), left, "{told}");
            if let Some(first) = new.first() {
                told = remember(&told, *first);
            }
        }
        assert_eq!(told, "mouse.tray");
    }
}
