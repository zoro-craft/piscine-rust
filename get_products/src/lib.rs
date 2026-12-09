pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    if arr.len() < 2 {
        return Vec::new();
    }
    let mut products = Vec::new();
    for i in 0..arr.len() {
        let mut product = 1;
        for j in 0..arr.len() {
            if i != j {
                product *= arr[j];
            }
        }
        products.push(product);
    }
    products
}
