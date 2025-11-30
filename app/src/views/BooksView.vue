<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AdminLayout from '../components/AdminLayout.vue'

interface Book {
  id: number
  title: string
  author: string
  category: string
  year: number
  total_copies: number
  available_copies: number
}

const books = ref<Book[]>([])
const filteredBooks = ref<Book[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

//search
const searchTitle = ref('')
const searchAuthor = ref('')
const searchCategory = ref('')
const searchYear = ref<number | null>(null)
const searching = ref(false)

//tambah buku
const showAddForm = ref(false)
const newBookTitle = ref('')
const newBookAuthor = ref('')
const newBookCategory = ref('')
const newBookYear = ref<number | null>(null)
const newBookCopies = ref<number | null>(1)
const saving = ref(false)

async function loadBooks() {
  loading.value = true
  error.value = null
  try {
    const res = await fetch('http://127.0.0.1:8000/books')
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const data: Book[] = await res.json()
    books.value = data
    filteredBooks.value = data
  } catch (e: any) {
    error.value = e.message ?? 'Gagal memuat data buku'
  } finally {
    loading.value = false
  }
}

async function runSearch() {
  if (
    !searchTitle.value.trim() &&
    !searchAuthor.value.trim() &&
    !searchCategory.value.trim() &&
    (searchYear.value === null || searchYear.value === undefined)
  ) {
    filteredBooks.value = books.value
    return
  }

  searching.value = true
  error.value = null
  try {
    const params = new URLSearchParams()

    if (searchTitle.value.trim()) {
      params.append('title', searchTitle.value.trim())
    }
    if (searchAuthor.value.trim()) {
      params.append('author', searchAuthor.value.trim())
    }
    if (searchCategory.value.trim()) {
      params.append('category', searchCategory.value.trim())
    }
    if (
      searchYear.value !== null &&
      searchYear.value !== undefined &&
      !Number.isNaN(searchYear.value)
    ) {
      params.append('year', String(searchYear.value))
    }

    const url = `http://127.0.0.1:8000/search?${params.toString()}`
    const res = await fetch(url)
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const data: Book[] = await res.json()
    filteredBooks.value = data
  } catch (e: any) {
    error.value = e.message ?? 'Gagal melakukan pencarian'
  } finally {
    searching.value = false
  }
}

async function addBook() {
  if (
    !newBookTitle.value.trim() ||
    !newBookAuthor.value.trim() ||
    !newBookCategory.value.trim() ||
    !newBookYear.value ||
    !newBookCopies.value ||
    newBookCopies.value <= 0
  ) {
    error.value = 'Semua field wajib diisi dan stok > 0'
    return
  }

  saving.value = true
  error.value = null
  try {
    const res = await fetch('http://127.0.0.1:8000/books', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        title: newBookTitle.value,
        author: newBookAuthor.value,
        category: newBookCategory.value,
        year: newBookYear.value,
        total_copies: newBookCopies.value,
      }),
    })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const created: Book = await res.json()

    books.value.push(created)
    filteredBooks.value = books.value

    newBookTitle.value = ''
    newBookAuthor.value = ''
    newBookCategory.value = ''
    newBookYear.value = null
    newBookCopies.value = 1
    showAddForm.value = false
  } catch (e: any) {
    error.value = e.message ?? 'Gagal menambah buku'
  } finally {
    saving.value = false
  }
}

async function deleteBook(id: number) {
  const ok = confirm(`Yakin hapus buku dengan ID ${id}?`)
  if (!ok) return

  try {
    const res = await fetch(`http://127.0.0.1:8000/books/${id}`, {
      method: 'DELETE',
    })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const success: boolean = await res.json()
    if (success) {
      books.value = books.value.filter((b) => b.id !== id)
      filteredBooks.value = filteredBooks.value.filter((b) => b.id !== id)
    } else {
      alert('Buku tidak ditemukan atau gagal dihapus')
    }
  } catch (e: any) {
    error.value = e.message ?? 'Gagal menghapus buku'
  }
}

onMounted(() => {
  loadBooks()
})
</script>

<template>
  <AdminLayout title="Books">
    <div class="min-h-full bg-gray-50 px-8 py-6 space-y-6">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-xl font-semibold text-gray-900">Daftar Buku</h2>
          <p class="text-sm text-gray-500">
            Kelola koleksi buku Sudut Buku
          </p>
        </div>
        <button
          class="px-4 py-2 text-sm font-medium rounded-full bg-indigo-600 text-white hover:bg-indigo-700 shadow-sm"
          @click="showAddForm = true"
        >
          + Tambah Buku
        </button>
      </div>

      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-5 space-y-4"
      >
        <h3 class="text-sm font-semibold text-gray-900">Filter buku</h3>

        <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div class="space-y-1">
            <label class="text-xs font-medium text-gray-700">Judul</label>
            <input
              v-model="searchTitle"
              type="text"
              class="w-full border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
              placeholder="Cari judul..."
              @keyup.enter="runSearch"
            />
          </div>

          <div class="space-y-1">
            <label class="text-xs font-medium text-gray-700">Penulis</label>
            <input
              v-model="searchAuthor"
              type="text"
              class="w-full border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
              placeholder="Cari penulis..."
              @keyup.enter="runSearch"
            />
          </div>

          <div class="space-y-1">
            <label class="text-xs font-medium text-gray-700">Kategori</label>
            <input
              v-model="searchCategory"
              type="text"
              class="w-full border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
              placeholder="Cari kategori..."
              @keyup.enter="runSearch"
            />
          </div>

          <div class="space-y-1">
            <label class="text-xs font-medium text-gray-700">Tahun</label>
            <input
              v-model.number="searchYear"
              type="number"
              class="w-full border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
              placeholder="Tahun terbit..."
              @keyup.enter="runSearch"
            />
          </div>
        </div>

        <div class="flex items-center gap-3">
          <button
            class="px-4 py-2 text-xs font-medium rounded-lg bg-indigo-600 text-white hover:bg-indigo-700 shadow-sm"
            @click="runSearch"
          >
            Cari
          </button>
          <span class="text-[11px] text-gray-500">
            Kombinasikan filter. Hanya buku yang cocok dengan semua kriteria
            yang akan ditampilkan.
          </span>
          <span v-if="searching" class="text-[11px] text-gray-400">
            Mencari...
          </span>
        </div>
      </section>

      <p v-if="error" class="text-sm text-red-600">{{ error }}</p>

      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm overflow-hidden"
      >
        <div
          class="px-6 py-3 border-b border-gray-200 flex justify-between items-center"
        >
          <span class="text-sm font-semibold text-gray-900">Data Buku</span>
          <span class="text-xs text-gray-500">
            {{ filteredBooks.length }} / {{ books.length }} buku
          </span>
        </div>

        <table class="w-full text-xs text-left">
          <thead class="bg-gray-50 text-gray-600">
            <tr>
              <th class="px-6 py-3 font-medium">ID</th>
              <th class="px-6 py-3 font-medium">Judul</th>
              <th class="px-6 py-3 font-medium">Penulis</th>
              <th class="px-6 py-3 font-medium">Kategori</th>
              <th class="px-6 py-3 font-medium">Tahun</th>
              <th class="px-6 py-3 font-medium">Stok</th>
              <th class="px-6 py-3 font-medium text-right">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-100">
            <tr
              v-for="book in filteredBooks"
              :key="book.id"
              class="hover:bg-gray-50"
            >
              <td class="px-6 py-3 text-gray-500">{{ book.id }}</td>
              <td class="px-6 py-3 font-medium text-gray-900">
                {{ book.title }}
              </td>
              <td class="px-6 py-3 text-gray-700">{{ book.author }}</td>
              <td class="px-6 py-3 text-gray-700">{{ book.category }}</td>
              <td class="px-6 py-3 text-gray-700">{{ book.year }}</td>
              <td class="px-6 py-3">
                <span
                  class="inline-flex items-center px-3 py-1 rounded-full text-[11px] font-semibold"
                  :class="book.available_copies > 0
                    ? 'bg-emerald-50 text-emerald-700'
                    : 'bg-red-50 text-red-700'"
                >
                  {{
                    book.available_copies > 0
                      ? `Ready (${book.available_copies}/${book.total_copies})`
                      : 'Stok habis'
                  }}
                </span>
              </td>
              <td class="px-6 py-3 text-right">
                <button
                  class="inline-flex px-3 py-1.5 text-[11px] rounded-full bg-red-600 text-white hover:bg-red-700"
                  @click="deleteBook(book.id)"
                >
                  Hapus
                </button>
              </td>
            </tr>

            <tr v-if="!loading && filteredBooks.length === 0">
              <td
                colspan="7"
                class="px-6 py-6 text-center text-gray-500 text-xs"
              >
                Tidak ada buku yang cocok.
              </td>
            </tr>
          </tbody>
        </table>
      </section>

      <div
        v-if="showAddForm"
        class="fixed inset-0 bg-black/30 flex items-center justify-center z-50"
      >
        <div
          class="bg-white rounded-2xl shadow-xl w-full max-w-md p-6 space-y-4"
        >
          <h3 class="text-sm font-semibold text-gray-900">
            Tambah Buku Baru
          </h3>

          <div class="space-y-3 text-xs">
            <div>
              <label class="block mb-1 text-gray-700">Judul</label>
              <input
                v-model="newBookTitle"
                type="text"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              />
            </div>
            <div>
              <label class="block mb-1 text-gray-700">Penulis</label>
              <input
                v-model="newBookAuthor"
                type="text"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              />
            </div>
            <div>
              <label class="block mb-1 text-gray-700">Kategori</label>
              <input
                v-model="newBookCategory"
                type="text"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              />
            </div>
            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="block mb-1 text-gray-700">Tahun</label>
                <input
                  v-model.number="newBookYear"
                  type="number"
                  class="w-full border border-gray-200 rounded-lg px-3 py-2"
                />
              </div>
              <div>
                <label class="block mb-1 text-gray-700">
                  Jumlah Eksemplar
                </label>
                <input
                  v-model.number="newBookCopies"
                  type="number"
                  min="1"
                  class="w-full border border-gray-200 rounded-lg px-3 py-2"
                />
              </div>
            </div>
          </div>

          <div class="flex justify-end gap-2 mt-2">
            <button
              class="px-3 py-1.5 text-xs rounded-full border border-gray-300 text-gray-700"
              @click="showAddForm = false"
              :disabled="saving"
            >
              Batal
            </button>
            <button
              class="px-4 py-1.5 text-xs rounded-full bg-indigo-600 text-white hover:bg-indigo-700 disabled:opacity-50"
              @click="addBook"
              :disabled="saving"
            >
              {{ saving ? 'Menyimpan...' : 'Simpan' }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </AdminLayout>
</template>
