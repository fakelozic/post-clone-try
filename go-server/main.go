package main

import (
	"encoding/json"
	"log"
	"net/http"

	"github.com/go-chi/chi/v5"
)

type Todo struct {
	ID     uint64 `json:"id"`
	Title  string `json:"title"`
	Status bool   `json:"status"`
}

var todos []Todo = []Todo{
	{ID: 1, Title: "first", Status: false},
	{ID: 2, Title: "second", Status: true},
	{ID: 3, Title: "third", Status: false},
}

func main() {
	r := chi.NewRouter()

	r.Get("/todos", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusOK)
		json.NewEncoder(w).Encode(todos)
	})

	r.Post("/todos", func(w http.ResponseWriter, r *http.Request) {
		var newTodo Todo
		err := json.NewDecoder(r.Body).Decode(&newTodo)
		if err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}

		todos = append(todos, newTodo)

		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusCreated)
		json.NewEncoder(w).Encode(newTodo)
	})

	err := http.ListenAndServe(":8080", r)
	if err != nil {
		log.Fatal("couldn't start the server:", err)
	}
}
