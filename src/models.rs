use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Sales,
    Marketing,
    Engineering,
    Product,
}

impl Category {
    pub fn all() -> [Category; 4] {
        [
            Category::Sales,
            Category::Marketing,
            Category::Engineering,
            Category::Product,
        ]
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Category::Sales => "Sales",
            Category::Marketing => "Marketing",
            Category::Engineering => "Engineering",
            Category::Product => "Product",
        }
    }

    pub fn from_str(s: &str) -> Option<Category> {
        match s.to_lowercase().as_str() {
            "sales" => Some(Category::Sales),
            "marketing" => Some(Category::Marketing),
            "engineering" => Some(Category::Engineering),
            "product" => Some(Category::Product),
            _ => None,
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Category::Sales => "blue",
            Category::Marketing => "purple",
            Category::Engineering => "green",
            Category::Product => "orange",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimeEntry {
    pub id: i64,
    pub category: Category,
    pub start_time: String,
    pub end_time: Option<String>,
    pub duration_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTimeEntry {
    pub category: Category,
    pub start_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DailySummary {
    pub date: String,
    pub sales_seconds: i64,
    pub marketing_seconds: i64,
    pub engineering_seconds: i64,
    pub product_seconds: i64,
    pub total_seconds: i64,
}

impl DailySummary {
    pub fn percentage(&self, category: Category) -> f64 {
        if self.total_seconds == 0 {
            return 0.0;
        }
        let seconds = match category {
            Category::Sales => self.sales_seconds,
            Category::Marketing => self.marketing_seconds,
            Category::Engineering => self.engineering_seconds,
            Category::Product => self.product_seconds,
        };
        (seconds as f64 / self.total_seconds as f64) * 100.0
    }

    pub fn formatted_duration(&self, category: Category) -> String {
        let seconds = match category {
            Category::Sales => self.sales_seconds,
            Category::Marketing => self.marketing_seconds,
            Category::Engineering => self.engineering_seconds,
            Category::Product => self.product_seconds,
        };
        format_duration(seconds)
    }
}

pub fn format_duration(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}
