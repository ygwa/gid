use serde::{Deserialize, Serialize};

/// 全局设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// 是否在切换时显示详细信息
    #[serde(default = "default_true")]
    pub verbose: bool,

    /// 是否启用颜色输出
    #[serde(default = "default_true")]
    pub color: bool,

    /// 自动模式：进入目录时是否自动切换身份
    #[serde(default)]
    pub auto_switch: bool,

    /// 是否在提交前检查身份
    #[serde(default = "default_true")]
    pub pre_commit_check: bool,

    /// 身份不匹配时是否阻止提交
    #[serde(default)]
    pub strict_mode: bool,

    /// 默认使用的编辑器
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,

    /// 全局 hooks 目录
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hooks_path: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            verbose: true,
            color: true,
            auto_switch: false,
            pre_commit_check: true,
            strict_mode: false,
            editor: None,
            hooks_path: None,
        }
    }
}

fn default_true() -> bool {
    true
}

impl Settings {
    /// 检查颜色输出是否启用
    /// 优先检查环境变量 GID_COLOR/NO_COLOR
    pub fn color_enabled(&self) -> bool {
        if let Ok(color_val) = std::env::var("GID_COLOR") {
            return color_val == "1" || color_val.to_lowercase() == "true";
        }
        if let Ok(no_color) = std::env::var("NO_COLOR") {
            return no_color.is_empty() || no_color == "0";
        }
        self.color
    }

    /// 检查 verbose 输出是否启用
    /// 优先检查环境变量 GID_VERBOSE
    pub fn verbose_enabled(&self) -> bool {
        if let Ok(verbose_val) = std::env::var("GID_VERBOSE") {
            return verbose_val == "1" || verbose_val.to_lowercase() == "true";
        }
        self.verbose
    }

    /// 获取编辑器配置
    /// 优先级: GID_EDITOR > EDITOR > settings.editor > None
    pub fn get_editor(&self) -> Option<String> {
        std::env::var("GID_EDITOR")
            .ok()
            .or_else(|| std::env::var("EDITOR").ok())
            .or_else(|| self.editor.clone())
    }

    /// 获取 hooks 路径配置
    pub fn get_hooks_path(&self) -> Option<String> {
        self.hooks_path.clone()
    }

    /// 检查自动切换是否启用
    pub fn is_auto_switch_enabled(&self) -> bool {
        self.auto_switch
    }

    /// 检查提交前检查是否启用
    pub fn is_pre_commit_check_enabled(&self) -> bool {
        self.pre_commit_check
    }

    /// 检查严格模式是否启用
    pub fn is_strict_mode_enabled(&self) -> bool {
        self.strict_mode
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert!(settings.verbose);
        assert!(settings.color);
        assert!(!settings.auto_switch);
        assert!(settings.pre_commit_check);
        assert!(!settings.strict_mode);
        assert!(settings.editor.is_none());
        assert!(settings.hooks_path.is_none());
    }

    #[test]
    fn test_color_enabled_default() {
        // 清除可能的环境变量
        std::env::remove_var("GID_COLOR");
        std::env::remove_var("NO_COLOR");

        let settings = Settings::default();
        assert!(settings.color_enabled());
    }

    #[test]
    fn test_color_enabled_gid_color() {
        std::env::set_var("GID_COLOR", "false");
        let settings = Settings::default();
        assert!(!settings.color_enabled());
        std::env::remove_var("GID_COLOR");
    }

    #[test]
    fn test_verbose_enabled_default() {
        std::env::remove_var("GID_VERBOSE");

        let settings = Settings::default();
        assert!(settings.verbose_enabled());
    }

    #[test]
    fn test_verbose_enabled_env() {
        std::env::set_var("GID_VERBOSE", "0");
        let settings = Settings::default();
        assert!(!settings.verbose_enabled());
        std::env::remove_var("GID_VERBOSE");
    }

    #[test]
    fn test_get_editor_priority() {
        // 测试 GID_EDITOR 优先级
        std::env::set_var("GID_EDITOR", "vim");
        std::env::set_var("EDITOR", "nano");

        let settings = Settings::default();
        assert_eq!(settings.get_editor(), Some("vim".to_string()));

        std::env::remove_var("GID_EDITOR");
        std::env::remove_var("EDITOR");
    }

    #[test]
    fn test_get_editor_fallback() {
        std::env::remove_var("GID_EDITOR");
        std::env::remove_var("EDITOR");

        let mut settings = Settings::default();
        settings.editor = Some("emacs".to_string());

        assert_eq!(settings.get_editor(), Some("emacs".to_string()));
    }

    #[test]
    fn test_is_auto_switch_enabled() {
        let settings = Settings::default();
        assert!(!settings.is_auto_switch_enabled());

        let mut settings = Settings::default();
        settings.auto_switch = true;
        assert!(settings.is_auto_switch_enabled());
    }

    #[test]
    fn test_is_pre_commit_check_enabled() {
        let settings = Settings::default();
        assert!(settings.is_pre_commit_check_enabled());
    }

    #[test]
    fn test_is_strict_mode_enabled() {
        let settings = Settings::default();
        assert!(!settings.is_strict_mode_enabled());
    }

    #[test]
    fn test_get_hooks_path() {
        let settings = Settings::default();
        assert!(settings.get_hooks_path().is_none());

        let mut settings = Settings::default();
        settings.hooks_path = Some("/path/to/hooks".to_string());
        assert_eq!(
            settings.get_hooks_path(),
            Some("/path/to/hooks".to_string())
        );
    }
}
