#[derive(Clone)]
pub struct HierarchyData {
    pub name: String,
    pub size: f32,
    pub category: String,
    pub children: Vec<HierarchyData>,
}

impl HierarchyData {
    pub fn create_sample_data() -> Self {
        Self {
            name: "Digital Universe".to_string(),
            size: 100.0,
            category: "Root".to_string(),
            children: vec![
                Self::create_tech_branch(),
                Self::create_science_branch(),
                Self::create_arts_branch(),
                Self::create_business_branch(),
                Self::create_education_branch(),
                Self::create_healthcare_branch(),
            ],
        }
    }

    fn create_tech_branch() -> Self {
        Self {
            name: "Technology".to_string(),
            size: 35.0,
            category: "Technology".to_string(),
            children: vec![
                Self { name: "AI & Machine Learning".to_string(), size: 15.0, category: "Technology".to_string(), children: vec![] },
                Self { name: "Web Development".to_string(), size: 12.0, category: "Technology".to_string(), children: vec![] },
                Self { name: "Mobile Apps".to_string(), size: 8.0, category: "Technology".to_string(), children: vec![] },
            ],
        }
    }

    fn create_science_branch() -> Self {
        Self {
            name: "Science".to_string(),
            size: 30.0,
            category: "Science".to_string(),
            children: vec![
                Self { name: "Physics Research".to_string(), size: 12.0, category: "Science".to_string(), children: vec![] },
                Self { name: "Biology Studies".to_string(), size: 10.0, category: "Science".to_string(), children: vec![] },
                Self { name: "Chemistry Labs".to_string(), size: 8.0, category: "Science".to_string(), children: vec![] },
            ],
        }
    }

    fn create_arts_branch() -> Self {
        Self {
            name: "Creative Arts".to_string(),
            size: 20.0,
            category: "Arts".to_string(),
            children: vec![
                Self { name: "Digital Art".to_string(), size: 8.0, category: "Arts".to_string(), children: vec![] },
                Self { name: "Music Production".to_string(), size: 7.0, category: "Arts".to_string(), children: vec![] },
                Self { name: "Creative Writing".to_string(), size: 5.0, category: "Arts".to_string(), children: vec![] },
            ],
        }
    }

    fn create_business_branch() -> Self {
        Self {
            name: "Business".to_string(),
            size: 15.0,
            category: "Business".to_string(),
            children: vec![
                Self { name: "Startups".to_string(), size: 8.0, category: "Business".to_string(), children: vec![] },
                Self { name: "Finance".to_string(), size: 4.0, category: "Business".to_string(), children: vec![] },
                Self { name: "Marketing".to_string(), size: 3.0, category: "Business".to_string(), children: vec![] },
            ],
        }
    }

    fn create_education_branch() -> Self {
        Self {
            name: "Education".to_string(),
            size: 18.0,
            category: "Education".to_string(),
            children: vec![
                Self { name: "K-12 Education".to_string(), size: 8.0, category: "Education".to_string(), children: vec![] },
                Self { name: "Higher Education".to_string(), size: 6.0, category: "Education".to_string(), children: vec![] },
                Self { name: "Online Learning".to_string(), size: 4.0, category: "Education".to_string(), children: vec![] },
            ],
        }
    }

    fn create_healthcare_branch() -> Self {
        Self {
            name: "Healthcare".to_string(),
            size: 12.0,
            category: "Healthcare".to_string(),
            children: vec![
                Self { name: "Medical Devices".to_string(), size: 5.0, category: "Healthcare".to_string(), children: vec![] },
                Self { name: "Pharmaceuticals".to_string(), size: 4.0, category: "Healthcare".to_string(), children: vec![] },
                Self { name: "Telemedicine".to_string(), size: 3.0, category: "Healthcare".to_string(), children: vec![] },
            ],
        }
    }

    pub fn create_large_dataset() -> Self {
        Self {
            name: "Large Organization".to_string(),
            size: 1000.0,
            category: "Root".to_string(),
            children: vec![
                Self::create_department("Engineering", 400.0, 5),
                Self::create_department("Product", 200.0, 4),
                Self::create_department("Sales", 150.0, 3),
                Self::create_department("Marketing", 120.0, 3),
                Self::create_department("Operations", 80.0, 2),
                Self::create_department("HR", 50.0, 2),
            ],
        }
    }

    fn create_department(name: &str, size: f32, team_count: usize) -> Self {
        let mut teams = Vec::new();
        let team_size = size / team_count as f32;
        
        for i in 0..team_count {
            teams.push(Self {
                name: format!("Team {}", i + 1),
                size: team_size * (0.8 + 0.4 * rand::random::<f32>()),
                category: name.to_string(),
                children: vec![],
            });
        }

        Self {
            name: name.to_string(),
            size,
            category: name.to_string(),
            children: teams,
        }
    }
}