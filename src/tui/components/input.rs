use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub struct InputField {
    pub label: String,
    pub value: String,
    pub placeholder: Option<String>,
    pub focused: bool,
    pub password: bool,
}

impl InputField {
    pub fn new(label: String) -> Self {
        Self {
            label,
            value: String::new(),
            placeholder: None,
            focused: false,
            password: false,
        }
    }

    pub fn with_placeholder(mut self, placeholder: String) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn with_password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    pub fn handle_input(&mut self, c: char) {
        self.value.push(c);
    }

    pub fn handle_backspace(&mut self) {
        self.value.pop();
    }

    pub fn handle_delete(&mut self) {
        // For simplicity, we just clear the field
        self.value.clear();
    }

    pub fn clear(&mut self) {
        self.value.clear();
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: String) {
        self.value = value;
    }

    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let label_style = if self.focused {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        // 渲染标签
        let label_widget = Paragraph::new(self.label.as_str())
            .style(label_style);
        
        let label_area = Rect {
            x: area.x,
            y: area.y,
            width: 15, // 固定标签宽度
            height: area.height,
        };
        frame.render_widget(label_widget, label_area);

        // 渲染输入框
        let display_text = if self.password && !self.value.is_empty() {
            "*".repeat(self.value.len())
        } else if self.value.is_empty() {
            self.placeholder.as_deref().unwrap_or("").to_string()
        } else {
            self.value.clone()
        };

        let input_style = if self.focused {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else if self.value.is_empty() && self.placeholder.is_some() {
            Style::default().fg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        };

        let input_widget = Paragraph::new(display_text)
            .style(input_style)
            .block(Block::default().borders(Borders::ALL));
        
        let input_area = Rect {
            x: label_area.x + label_area.width + 1,
            y: area.y,
            width: area.width - label_area.width - 1,
            height: area.height,
        };
        frame.render_widget(input_widget, input_area);
    }

    pub fn render_with_button(&self, frame: &mut Frame, area: Rect, button_text: &str) {
        let label_style = if self.focused {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        // 渲染标签
        let label_widget = Paragraph::new(self.label.as_str())
            .style(label_style);
        
        let label_area = Rect {
            x: area.x,
            y: area.y,
            width: 15, // 固定标签宽度
            height: area.height,
        };
        frame.render_widget(label_widget, label_area);

        // 计算按钮区域
        let button_width = 3;
        let input_width = area.width - label_area.width - 2 - button_width; // 标签 + 间距 + 按钮

        // 渲染输入框
        let display_text = if self.password && !self.value.is_empty() {
            "*".repeat(self.value.len())
        } else if self.value.is_empty() {
            self.placeholder.as_deref().unwrap_or("").to_string()
        } else {
            self.value.clone()
        };

        let input_style = if self.focused {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else if self.value.is_empty() && self.placeholder.is_some() {
            Style::default().fg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        };

        let input_widget = Paragraph::new(display_text)
            .style(input_style)
            .block(Block::default().borders(Borders::ALL));
        
        let input_area = Rect {
            x: label_area.x + label_area.width + 1,
            y: area.y,
            width: input_width,
            height: area.height,
        };
        frame.render_widget(input_widget, input_area);

        // 渲染按钮
        let button_widget = Paragraph::new(button_text)
            .style(Style::default().fg(Color::Cyan))
            .alignment(Alignment::Center);
        
        let button_area = Rect {
            x: input_area.x + input_area.width + 1,
            y: area.y,
            width: button_width,
            height: area.height,
        };
        frame.render_widget(button_widget, button_area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_field_creation() {
        let field = InputField::new("Test Label".to_string());
        assert_eq!(field.label, "Test Label");
        assert_eq!(field.value, "");
        assert!(!field.focused);
        assert!(!field.password);
    }

    #[test]
    fn test_input_field_with_placeholder() {
        let field = InputField::new("Test".to_string())
            .with_placeholder("Enter text".to_string());
        assert_eq!(field.placeholder, Some("Enter text".to_string()));
    }

    #[test]
    fn test_input_field_input() {
        let mut field = InputField::new("Test".to_string());
        field.handle_input('a');
        field.handle_input('b');
        assert_eq!(field.value, "ab");
    }

    #[test]
    fn test_input_field_backspace() {
        let mut field = InputField::new("Test".to_string());
        field.handle_input('a');
        field.handle_input('b');
        field.handle_backspace();
        assert_eq!(field.value, "a");
    }

    #[test]
    fn test_input_field_password() {
        let mut field = InputField::new("Test".to_string())
            .with_password(true);
        field.handle_input('a');
        field.handle_input('b');
        assert_eq!(field.value, "ab");
        // 注意：实际渲染时会显示为 "**"
    }
}