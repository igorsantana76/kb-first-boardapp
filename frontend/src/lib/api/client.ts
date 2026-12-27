// Typed API client. This is the ONLY module that knows about fetch, URLs and
// the backend's error envelope; components talk to `api` and catch `ApiError`.

import type {
  Board,
  BoardDetail,
  Card,
  Column,
  CreateBoardPayload,
  CreateCardPayload,
  CreateColumnPayload,
  ErrorResponse,
  HealthResponse,
  MoveCardPayload,
  UpdateCardPayload,
  UpdateColumnPayload,
} from './types';

/** Error thrown for any non-2xx response or network failure. */
export class ApiError extends Error {
  readonly status: number;
  readonly code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
  }
}

const configuredBase = import.meta.env.VITE_API_BASE_URL;
const API_BASE = (typeof configuredBase === 'string' ? configuredBase : '').replace(/\/+$/, '');

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers: Record<string, string> = {
    Accept: 'application/json',
    ...(init.body !== undefined ? { 'Content-Type': 'application/json' } : {}),
  };

  let response: Response;
  try {
    response = await fetch(`${API_BASE}${path}`, { ...init, headers });
  } catch {
    throw new ApiError(0, 'network_error', 'Não foi possível conectar ao servidor KeyBoard.');
  }

  if (!response.ok) {
    let code = 'http_error';
    let message = `Erro HTTP ${response.status}`;
    try {
      const body = (await response.json()) as Partial<ErrorResponse>;
      if (body.error?.code) code = body.error.code;
      if (body.error?.message) message = body.error.message;
    } catch {
      // Non-JSON error body: keep the generic message.
    }
    throw new ApiError(response.status, code, message);
  }

  if (response.status === 204) {
    return undefined as T;
  }

  return (await response.json()) as T;
}

function jsonBody(payload: unknown): string {
  return JSON.stringify(payload);
}

function segment(value: string): string {
  return encodeURIComponent(value);
}

export const api = {
  health: (): Promise<HealthResponse> => request<HealthResponse>('/health'),

  listBoards: (): Promise<Board[]> => request<Board[]>('/api/boards'),

  createBoard: (payload: CreateBoardPayload): Promise<Board> =>
    request<Board>('/api/boards', { method: 'POST', body: jsonBody(payload) }),

  getBoard: (boardId: string): Promise<BoardDetail> =>
    request<BoardDetail>(`/api/boards/${segment(boardId)}`),

  createColumn: (boardId: string, payload: CreateColumnPayload): Promise<Column> =>
    request<Column>(`/api/boards/${segment(boardId)}/columns`, {
      method: 'POST',
      body: jsonBody(payload),
    }),

  updateColumn: (columnId: string, payload: UpdateColumnPayload): Promise<Column> =>
    request<Column>(`/api/columns/${segment(columnId)}`, {
      method: 'PATCH',
      body: jsonBody(payload),
    }),

  deleteColumn: (columnId: string): Promise<void> =>
    request<void>(`/api/columns/${segment(columnId)}`, { method: 'DELETE' }),

  createCard: (columnId: string, payload: CreateCardPayload): Promise<Card> =>
    request<Card>(`/api/columns/${segment(columnId)}/cards`, {
      method: 'POST',
      body: jsonBody(payload),
    }),

  getCard: (cardId: string): Promise<Card> => request<Card>(`/api/cards/${segment(cardId)}`),

  updateCard: (cardId: string, payload: UpdateCardPayload): Promise<Card> =>
    request<Card>(`/api/cards/${segment(cardId)}`, {
      method: 'PATCH',
      body: jsonBody(payload),
    }),

  moveCard: (cardId: string, payload: MoveCardPayload): Promise<Card> =>
    request<Card>(`/api/cards/${segment(cardId)}/move`, {
      method: 'POST',
      body: jsonBody(payload),
    }),

  deleteCard: (cardId: string): Promise<void> =>
    request<void>(`/api/cards/${segment(cardId)}`, { method: 'DELETE' }),
};
