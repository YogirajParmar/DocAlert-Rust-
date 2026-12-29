export interface Document {
  id: number;
  assetId: number | null;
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
  assetId: number | null;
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

export interface Asset {
  id: number;
  kind: string;
  vehicleNumber: string;
  category: string | null;
  purchaseDate: string | null;
  ageOverride: number | null;
  age: number | null;
  location: string | null;
}
