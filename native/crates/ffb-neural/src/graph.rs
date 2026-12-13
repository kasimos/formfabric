#[derive(Debug, Clone, Default)]
pub struct MeshGraph {
    pub row: Vec<u32>,
    pub neighbors: Vec<u32>,
}

impl MeshGraph {
    pub fn from_edges(vertices: usize, edges: impl IntoIterator<Item = [u32; 2]>) -> MeshGraph {
        let mut lists: Vec<Vec<u32>> = (0..vertices as u32).map(|v| vec![v]).collect();
        for [a, b] in edges {
            if a == b || a as usize >= vertices || b as usize >= vertices {
                continue;
            }
            lists[a as usize].push(b);
            lists[b as usize].push(a);
        }
        let mut row = Vec::with_capacity(vertices + 1);
        let mut neighbors = Vec::new();
        row.push(0);
        for mut l in lists {
            l.sort_unstable();
            l.dedup();
            neighbors.extend(l);
            row.push(neighbors.len() as u32);
        }
        MeshGraph { row, neighbors }
    }

    pub fn from_triangles(vertices: usize, triangles: &[[u32; 3]]) -> MeshGraph {
        MeshGraph::from_edges(vertices, triangles.iter().flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]))
    }

    pub fn from_tets(vertices: usize, tets: &[[u32; 4]]) -> MeshGraph {
        MeshGraph::from_edges(vertices, tets.iter().flat_map(|t| [[t[0], t[1]], [t[0], t[2]], [t[0], t[3]], [t[1], t[2]], [t[1], t[3]], [t[2], t[3]]]))
    }

    pub fn vertices(&self) -> usize {
        self.row.len().saturating_sub(1)
    }

    pub fn of(&self, v: usize) -> &[u32] {
        &self.neighbors[self.row[v] as usize..self.row[v + 1] as usize]
    }
}
