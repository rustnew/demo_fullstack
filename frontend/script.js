// 🔗 URL du backend Rust
const API_URL = 'http://127.0.0.1:8000/api/tasks';

// 🔍 Éléments DOM
const taskList = document.getElementById('taskList');
const taskForm = document.getElementById('taskForm');
const taskInput = document.getElementById('taskInput');

// 🔄 Charger toutes les tâches
async function loadTasks() {
  try {
    const res = await fetch(API_URL);
    if (!res.ok) throw new Error('Échec du chargement');

    const tasks = await res.json();

    taskList.innerHTML = ''; // Vide la liste

    tasks.forEach(task => {
      const li = document.createElement('li');
      if (task.completed) li.classList.add('completed');

      li.innerHTML = `
        <span class="task-text">${task.title}</span>
        <button class="delete-btn" data-id="${task.id}">×</button>
      `;

      // Clic sur le texte → bascule le statut
      li.querySelector('.task-text').addEventListener('click', () => toggleTask(task.id));

      // Clic sur la croix → supprime
      li.querySelector('.delete-btn').addEventListener('click', () => deleteTask(task.id));

      taskList.appendChild(li);
    });
  } catch (err) {
    console.error('Erreur chargement tâches:', err);
    taskList.innerHTML = '<li style="color:red">❌ Impossible de charger les tâches</li>';
  }
}

// ➕ Ajouter une tâche
taskForm.addEventListener('submit', async (e) => {
  e.preventDefault();
  const title = taskInput.value.trim();
  if (!title) return;

  try {
    await fetch(API_URL, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ title })
    });

    taskInput.value = '';
    loadTasks(); // Recharge après ajout
  } catch (err) {
    console.error('Erreur ajout tâche:', err);
    alert('Erreur réseau');
  }
});

// ✅ Basculer le statut (PUT /api/tasks/:id)
async function toggleTask(id) {
  try {
    await fetch(`${API_URL}/${id}`, {
      method: 'PUT'
    });
    loadTasks(); // Recharge pour refléter le changement
  } catch (err) {
    console.error('Erreur toggle:', err);
  }
}

// ❌ Supprimer une tâche
async function deleteTask(id) {
  if (!confirm('Supprimer cette tâche ?')) return;

  try {
    await fetch(`${API_URL}/${id}`, {
      method: 'DELETE'
    });
    loadTasks(); // Recharge après suppression
  } catch (err) {
    console.error('Erreur suppression:', err);
  }
}

// 🚀 Charger les tâches au démarrage
document.addEventListener('DOMContentLoaded', loadTasks);