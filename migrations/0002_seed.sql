-- Seed initial jobs
INSERT INTO jobs (title, description, required_skills) VALUES
('Rust Backend Engineer', 'Build reliable services in Rust', json_array('rust', 'tokio', 'sql')),
('Frontend Developer', 'Build interactive UIs', json_array('javascript', 'react', 'css')),
('Data Engineer', 'Pipelines and data quality', json_array('python', 'sql', 'airflow'));

-- Seed initial candidates
INSERT INTO candidates (name, skills) VALUES
('Alice', json_array('rust', 'tokio', 'docker')),
('Bob', json_array('javascript', 'react', 'sql')),
('Charlie', json_array('python', 'sql', 'aws'));
