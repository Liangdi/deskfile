use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

#[derive(Debug, Clone)]
pub struct SelectField {
    pub label: String,
    pub options: Vec<String>,
    pub selected_index: usize,
    pub focused: bool,
    pub expanded: bool,
}

impl SelectField {
    pub fn new(label: String, options: Vec<String>) -> Self {
        Self {
            label,
            options,
            selected_index: 0,
            focused: false,
            expanded: false,
        }
    }

    pub fn get_selected(&self) -> Option<&String> {
        self.options.get(self.selected_index)
    }

    pub fn set_selected(&mut self, index: usize) {
        if index < self.options.len() {
            self.selected_index = index;
        }
    }

    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.expanded = false;
        }
    }

    pub fn next_option(&mut self) {
        if !self.options.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.options.len();
        }
    }

    pub fn previous_option(&mut self) {
        if !self.options.is_empty() {
            if self.selected_index == 0 {
                self.selected_index = self.options.len() - 1;
            } else {
                self.selected_index -= 1;
            }
        }
    }

    pub fn toggle_expanded(&mut self) {
        if self.focused {
            self.expanded = !self.expanded;
        }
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

        // 渲染选择框
        let selected_text = self.get_selected()
            .map(|s| s.as_str())
            .unwrap_or("");
        
        let select_style = if self.focused {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        };

        let display_text = format!("{} ▼", selected_text);
        let select_widget = Paragraph::new(display_text.as_str())
            .style(select_style)
            .block(Block::default().borders(Borders::ALL));
        
        let select_area = Rect {
            x: label_area.x + label_area.width + 1,
            y: area.y,
            width: area.width - label_area.width - 1,
            height: area.height,
        };
        frame.render_widget(select_widget, select_area);

        // 如果展开，渲染下拉列表
        if self.expanded {
            self.render_dropdown(frame, select_area);
        }
    }

    fn render_dropdown(&self, frame: &mut Frame, select_area: Rect) {
        if self.options.is_empty() {
            return;
        }

        let dropdown_height = self.options.len().min(5) as u16 + 2; // +2 for borders
        let dropdown_area = Rect {
            x: select_area.x,
            y: select_area.y + select_area.height,
            width: select_area.width,
            height: dropdown_height,
        };

        // 清空背景
        frame.render_widget(Clear, dropdown_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::White));

        let inner_area = block.inner(dropdown_area);
        frame.render_widget(block, dropdown_area);

        let option_height = 1;
        for (i, option) in self.options.iter().enumerate() {
            let option_area = Rect {
                x: inner_area.x,
                y: inner_area.y + (i as u16 * option_height),
                width: inner_area.width,
                height: option_height,
            };

            let style = if i == self.selected_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let option_widget = Paragraph::new(option.as_str())
                .style(style);
            frame.render_widget(option_widget, option_area);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_field_creation() {
        let options = vec!["Option 1".to_string(), "Option 2".to_string()];
        let field = SelectField::new("Test Label".to_string(), options.clone());
        
        assert_eq!(field.label, "Test Label");
        assert_eq!(field.options, options);
        assert_eq!(field.selected_index, 0);
        assert!(!field.focused);
        assert!(!field.expanded);
    }

    #[test]
    fn test_select_field_navigation() {
        let options = vec!["Option 1".to_string(), "Option 2".to_string(), "Option 3".to_string()];
        let mut field = SelectField::new("Test".to_string(), options);
        
        assert_eq!(field.get_selected(), Some(&"Option 1".to_string()));
        
        field.next_option();
        assert_eq!(field.get_selected(), Some(&"Option 2".to_string()));
        
        field.next_option();
        assert_eq!(field.get_selected(), Some(&"Option 3".to_string()));
        
        field.next_option();
        assert_eq!(field.get_selected(), Some(&"Option 1".to_string())); // Wrap around
        
        field.previous_option();
        assert_eq!(field.get_selected(), Some(&"Option 3".to_string()));
    }

    #[test]
    fn test_select_field_focus() {
        let options = vec!["Option 1".to_string()];
        let mut field = SelectField::new("Test".to_string(), options);
        
        field.set_focus(true);
        assert!(field.focused);
        
        field.toggle_expanded();
        assert!(field.expanded);
        
        field.set_focus(false);
        assert!(!field.focused);
        assert!(!field.expanded); // Should collapse when losing focus
    }
}