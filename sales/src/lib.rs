#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}

impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }

    pub fn insert_item(&mut self, s: &Store, ele: String) {
        for (name, price) in &s.products {
            if *name == ele {
                self.items.push((name.clone(), *price));
            }
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut prices: Vec<f32> = self.items.iter().map(|(_, price)| *price).collect();
        prices.sort_by(|a, b| a.total_cmp(b));

        let free_count = prices.len() / 3;
        let free: f32 = prices.iter().take(free_count).sum();
        let total: f32 = prices.iter().sum();
        let ratio = (total - free) / total;

        self.receipt = prices
            .iter()
            .map(|price| (price * ratio * 100.0).round() / 100.0)
            .collect();
        self.receipt.sort_by(|a, b| a.total_cmp(b));
        self.receipt.clone()
    }
}
