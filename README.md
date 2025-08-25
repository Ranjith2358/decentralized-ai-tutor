# AI Learning Platform

A modern, user-friendly learning platform built with HTML, CSS, and JavaScript that provides an intuitive interface for managing courses and tracking learning progress.

## Features

- **Modern UI/UX**: Clean, responsive design with smooth animations and hover effects
- **User Authentication**: Sign in and sign up functionality with local storage
- **Course Dashboard**: Overview of all courses with progress tracking
- **Detailed Course View**: Module-wise progress tracking within each course
- **Progress Visualization**: Visual progress bars and status indicators
- **Responsive Design**: Works seamlessly on desktop, tablet, and mobile devices

## Pages

1. **Home Page**: Welcome screen with platform introduction and sign-in option
2. **Sign In/Sign Up**: User authentication forms
3. **Dashboard**: Overview of courses, statistics, and progress
4. **Course Detail**: Detailed view of individual courses with module progress

## Getting Started

### Prerequisites

- Node.js (v14 or later)
- npm or yarn

### Installation

1. **Clone or download the project**
   ```bash
   cd decentralized-ai-tutor
   ```

2. **Install dependencies**
   ```bash
   npm install
   ```

3. **Start the development server**
   ```bash
   npm start
   ```

4. **Open your browser**
   The application will automatically open at `http://localhost:8080`

### Alternative: Simple HTTP Server

If you don't want to install Node.js, you can use any simple HTTP server:

**Using Python (Python 3):**
```bash
python -m http.server 8080
```

**Using Python (Python 2):**
```bash
python -m SimpleHTTPServer 8080
```

**Using PHP:**
```bash
php -S localhost:8080
```

Then open `http://localhost:8080` in your browser.

## Usage

### First Time Users

1. Open the application in your browser
2. Click "Sign In & Start Learning" on the home page
3. Click "Sign Up" to create a new account
4. Fill in your name, email, and password
5. You'll be redirected to the dashboard

### Existing Users

1. Click "Sign In" on the home page
2. Enter your email and password
3. Access your dashboard with all your courses

### Navigating the Platform

- **Dashboard**: View all courses, overall progress, and statistics
- **Course Cards**: Click on any course card to view detailed progress
- **Course Detail**: See module-wise progress and status
- **Navigation**: Use the top navigation bar to move between sections

## Project Structure

```
decentralized-ai-tutor/
├── index.html          # Main HTML file
├── styles.css          # CSS styling
├── script.js           # JavaScript functionality
├── package.json        # Project configuration
└── README.md           # This file
```

## Features in Detail

### Authentication System
- Local storage-based user management
- Form validation and error handling
- Persistent login sessions

### Course Management
- 4 sample courses with realistic content
- Progress tracking for each course
- Module-level progress monitoring
- Status indicators (Completed, In Progress, Not Started)

### Dashboard Analytics
- Total courses count
- Completed courses
- Courses in progress
- Overall progress percentage

### Responsive Design
- Mobile-first approach
- CSS Grid and Flexbox layouts
- Smooth transitions and animations
- Touch-friendly interface

## Customization

### Adding New Courses

Edit the `mockCourses` array in `script.js`:

```javascript
{
    id: "course5",
    title: "New Course Title",
    description: "Course description",
    totalModules: 5,
    completedModules: 0,
    progress: 0.0,
    modules: [
        { id: "m1", title: "Module 1", status: "not-started", description: "Module description" },
        // Add more modules...
    ]
}
```

### Styling Changes

Modify `styles.css` to customize:
- Color scheme
- Typography
- Layout spacing
- Animations

### Functionality Extensions

Enhance `script.js` to add:
- Real backend integration
- User profile management
- Course completion tracking
- Achievement system

## Browser Support

- Chrome (recommended)
- Firefox
- Safari
- Edge
- Mobile browsers

## Development

### Development Mode

For development with auto-reload:
```bash
npm run dev
```

### Building

This is a static HTML application, so no build step is required. Simply serve the files with any HTTP server.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## License

This project is licensed under the MIT License.

## Support

If you encounter any issues or have questions:
1. Check the browser console for errors
2. Ensure all files are in the same directory
3. Verify the HTTP server is running correctly
4. Check that JavaScript is enabled in your browser

## Future Enhancements

- Backend API integration
- Database storage
- User profiles and preferences
- Course content management
- Assessment and quizzes
- Social learning features
- Mobile app development
