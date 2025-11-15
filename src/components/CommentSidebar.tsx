import React from 'react';
import './CommentSidebar.css';
import { CellComment } from '../types';

interface CommentSidebarProps {
  comments: CellComment[];
  onReply: (commentId: string, reply: CellComment) => void;
}

const CommentSidebar: React.FC<CommentSidebarProps> = ({ comments, onReply }) => {
  return (
    <div className="comment-sidebar">
      <h3>Comments</h3>
      {comments.map((comment) => (
        <div key={comment.id} className="comment">
          <div className="comment-author">{comment.author}</div>
          <div className="comment-text">{comment.text}</div>
          {comment.replies.map((reply) => (
            <div key={reply.id} className="reply">
              <div className="comment-author">{reply.author}</div>
              <div className="comment-text">{reply.text}</div>
            </div>
          ))}
          <button onClick={() => onReply(comment.id, { id: '', author: 'User', text: 'New reply', replies: [] })}>Reply</button>
        </div>
      ))}
    </div>
  );
};

export default CommentSidebar;
