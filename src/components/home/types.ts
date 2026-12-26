export interface Document {
  id: number;
  vehicleNumber: string;
  vehicleType: string;
  issueDate: string;
  expirationDate: string;
  documentType: string | null;
  userId: number;
  deleted: boolean;
  deletedAt: string | null;
  createdAt: string | null;
  updatedAt: string | null;
}

export interface DocumentFormData {
  vehicleNumber: string;
  vehicleType: string;
  issueDate: string;
  expirationDate: string;
  documentType: string;
}

export interface DocumentStats {
  totalDocuments: number;
  expiredDocs: number;
  expiringThisMonth: number;
}
