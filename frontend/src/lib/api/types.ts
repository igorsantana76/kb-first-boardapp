// API types mirroring backend/src/models (see /openapi.json for the contract).

export type Priority = 'low' | 'medium' | 'high' | 'urgent';

export const PRIORITIES: readonly Priority[] = ['low', 'medium', 'high', 'urgent'];

export const PRIORITY_LABELS: Record<Priority, string> = {
  low: 'Baixa',
  medium: 'Média',
  high: 'Alta',
  urgent: 'Urgente',
};

export interface Board {
  id: string;
  name: string;
  key_prefix: string;
  created_at: string;
  updated_at: string;
}

export interface Column {
  id: string;
  board_id: string;
  name: string;
  position: number;
  wip_limit: number | null;
  created_at: string;
}

export interface Card {
  id: string;
  board_id: string;
  column_id: string;
  code: string;
  title: string;
  description: string;
  priority: Priority;
  position: number;
  created_at: string;
  updated_at: string;
}

export interface ColumnDetail extends Column {
  cards: Card[];
}

export interface BoardDetail extends Board {
  columns: ColumnDetail[];
}

export interface HealthResponse {
  status: string;
}

export interface ErrorBody {
  code: string;
  message: string;
}

export interface ErrorResponse {
  error: ErrorBody;
}

// ---- request payloads ------------------------------------------------------

export interface CreateBoardPayload {
  name: string;
  key_prefix?: string;
  with_default_columns?: boolean;
}

export interface CreateColumnPayload {
  name: string;
  wip_limit?: number | null;
}

export interface UpdateColumnPayload {
  name?: string;
  position?: number;
  wip_limit?: number | null;
}

export interface CreateCardPayload {
  title: string;
  description?: string;
  priority?: Priority;
}

export interface UpdateCardPayload {
  title?: string;
  description?: string;
  priority?: Priority;
}

export interface MoveCardPayload {
  target_column_id: string;
  position: number;
}
